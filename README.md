# SCRAA — Supply Chain Resilience Autonomous Agent

[![Build Status](https://github.com/loveiiei/fitmelab-htf2026/actions/workflows/build.yml/badge.svg)](https://github.com/loveiiei/fitmelab-htf2026/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Built_with-Rust-black?style=flat-square&logo=rust&logoColor=white)
![Slint UI](https://img.shields.io/badge/UI-Slint-1E3050?style=flat-square)
![Gemini AI](https://img.shields.io/badge/AI-Gemini_2.5_Flash-8E75B2?style=flat-square&logo=google&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows-00d4ff?style=flat-square)

SCRAA is a desktop intelligence platform that monitors global supply chain disruptions, automatically assesses their financial and operational impact, and generates prioritised mitigation actions — all with a human-in-the-loop approval layer before anything is executed.

Built in Rust, powered by Google Gemini 2.5 Flash, and shipped as a single native binary with a dark-themed GUI.

---

## Table of Contents

1. [Architecture](https://www.google.com/search?q=%23architecture)
2. [Who Is This For](https://www.google.com/search?q=%23who-is-this-for)
3. [What Problem Does It Solve](https://www.google.com/search?q=%23what-problem-does-it-solve)
4. [How It Works](https://www.google.com/search?q=%23how-it-works)
5. [Prerequisites](https://www.google.com/search?q=%23prerequisites)
6. [Installation & Running](https://www.google.com/search?q=%23installation--running)
7. [Application Walkthrough](https://www.google.com/search?q=%23application-walkthrough)

* [Header Bar](https://www.google.com/search?q=%23header-bar)
* [Tab 0 — Risk Dashboard](https://www.google.com/search?q=%23tab-0--risk-dashboard)
* [Tab 1 — Scenarios](https://www.google.com/search?q=%23tab-1--scenarios)
* [Tab 2 — Actions](https://www.google.com/search?q=%23tab-2--actions)
* [Tab 3 — Reasoning Trace](https://www.google.com/search?q=%23tab-3--reasoning-trace)
* [Tab 4 — History](https://www.google.com/search?q=%23tab-4--history)
* [Tab 5 — SC Graph](https://www.google.com/search?q=%23tab-5--sc-graph)
* [Bottom Bar — Disruption Presets](https://www.google.com/search?q=%23bottom-bar--disruption-presets)

1. [Field Reference](https://www.google.com/search?q=%23field-reference)
2. [Mock Data Reference](https://www.google.com/search?q=%23mock-data-reference)
3. [Configuration](https://www.google.com/search?q=%23configuration)

---

## Architecture

```
hackthon/
├── crates/
│   ├── core/                        # Business logic (no UI dependency)
│   │   └── src/
│   │       ├── agent/               # 5-layer pipeline Orchestrator
│   │       ├── gemini.rs            # Gemini 2.5 Flash API client
│   │       ├── models.rs            # Domain types 
│   │       ├── mock_data.rs         # Multi-region simulated supply chain
│   │       ├── news_monitor.rs      # GDELT polling
│   │       ├── persistence.rs       # SQLite read/write
│   │       └── state.rs             # Shared app state
│   │
│   └── ui/                          # GUI layer
│       ├── src/main.rs              # Tokio runtime & event wiring
│       └── ui/main.slint            # Slint declarative UI definition
│
└── Cargo.toml                       # Workspace manifest

```

### Key Technology Choices

| Component | Technology | Reason |
| --- | --- | --- |
| Language | Rust | Memory safety, zero-cost abstractions, single-binary deployment |
| GUI | Slint 1.13 | Native rendering, declarative UI, no Electron/WebView overhead |
| Async runtime | Tokio | Agent pipeline runs concurrently without blocking the UI thread |
| AI | Gemini 2.5 Flash | Low latency, strong JSON mode reliability, free tier available |
| Database | SQLite (rusqlite) | Zero-dependency persistence, WAL mode for concurrent read/write |
| HTTP | reqwest (rustls) | No OpenSSL dependency, cross-platform TLS |

### Threading Model

```
Main Thread (Slint)          Tokio Runtime
      │                            │
      │    50ms poll timer         │
      │◄── read mpsc channel ──────│◄── AgentOrchestrator (per disruption)
      │                            │◄── NewsMonitor (continuous, 5min interval)
      │
      └── All UI mutations happen here (Slint is single-threaded)
```

The UI thread never blocks. The agent and news monitor run in Tokio tasks and communicate back via an unbounded mpsc channel. The 50ms timer drains the channel and updates Slint properties on the main thread
---

## Who Is This For

| Audience | What they get from SCRAA |
| --- | --- |
| **Supply Chain Managers** | Instant impact assessment when a disruption is detected — no spreadsheets, no waiting for analysts |
| **Procurement Teams** | Specific, ranked actions to take (contact suppliers, re-route shipments, build buffer stock) with cost estimates |
| **Finance / Risk Officers** | Revenue-at-risk figures, supplier health scores, and buffer stock cost projections in one dashboard |
| **IT / Engineers** | A fully auditable agent pipeline: every AI decision is traceable, every prompt and response logged |
| **Senior Management** | Auto-escalation when risk exceeds configurable thresholds; full decision transparency |

---

## What Problem Does It Solve

Modern supply chains span continents. When the Red Sea closes, a Korean port floods, or a key supplier files for insolvency, procurement teams face three painful hours of manual work just to answer: *"How bad is this for us, and what do we do first?"*

SCRAA compresses that analysis from hours to minutes by:

* **Automatically mapping** which of your suppliers are exposed to a disruption based on their shipping routes and waypoints
* **Calculating** exact inventory runway (days of stock remaining) per component before a production stoppage
* **Generating** 3–5 prioritised mitigation scenarios with cost, delay, and service-level trade-offs
* **Producing** ready-to-execute actions — supplier emails, purchase orders, route change directives — and routing them through your approval thresholds before anything leaves the building
* **Visualizing** the blast radius of disruptions across a live Supply Chain Dependency Graph
* **Watching the news 24/7** via GDELT's public news API, classifying headlines with AI, and alerting you the moment a supply chain threat appears

---

## How It Works

When a disruption is triggered, the agent runs a five-layer pipeline:

```
Disruption Event
      │
      ▼
┌─────────────────────────────────────────────────────┐
│  Layer 1: Perception                                 │
│  Cross-references disruption regions against         │
│  supplier shipping routes. Identifies exposed        │
│  suppliers. Classifies disruption type.              │
└────────────────────────┬────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│  Layer 2: Risk Assessment                            │
│  Calculates inventory runway per component.          │
│  Computes production days at risk and revenue        │
│  at risk. Scores overall risk 0–100 via LLM.        │
│  Generates ERP signals + buffer recommendations.    │
└────────────────────────┬────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│  Layer 3: Mitigation Planning                        │
│  Generates 3–5 mitigation scenarios. Ranks them     │
│  by cost, delay, and service level impact.           │
│  Marks the recommended scenario.                    │
└────────────────────────┬────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│  Layer 4: Action Generation                          │
│  Produces concrete actions (emails, POs, re-routes, │
│  buffer stock orders, escalations).                 │
│  Applies HITL thresholds — low-risk actions are     │
│  auto-approved; high-risk ones require sign-off.    │
└────────────────────────┬────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────┐
│  Layer 5: Memory                                     │
│  Saves the full analysis run to SQLite.              │
│  Records lessons learned for future reference.       │
└─────────────────────────────────────────────────────┘

```

Every step's AI prompt, AI response, confidence score, and duration is recorded in the Reasoning Trace tab so decisions are always explainable.

---

## Prerequisites

| Requirement | Notes |
| --- | --- |
| **Rust** (stable ≥ 1.78) | Install via [rustup.rs](https://rustup.rs) |
| **Google Gemini API key** | Free tier available at [Google AI Studio](https://aistudio.google.com) |
| A Linux / macOS / Windows desktop | Slint renders natively on all three |

No database server, no Docker, no external services beyond the Gemini API.

---

## Installation & Running

You can install a pre-build binary from the [Releases page](https://github.com/LoveIiei/FitmeLab-HTF2026/releases/tag/v1.0.0) ***Followed*** the guideline on the release page. Or build from source with your Gemini API key for the best experience.

**1. Clone the repository**

```bash
git clone https://github.com/LoveIiei/FitmeLab-HTF2026.git
cd hackthon

```

**2. Inject your Gemini API key and build**

SCRAA bakes the API key directly into the binary at compile time for ease of distribution. You must provide it during the build step:

```bash
# On Linux/macOS
env GEMINI_API_KEY="your_key_here" cargo build --release -p scraa-ui

# Or export it first
export GEMINI_API_KEY="your_key_here"
cargo build --release -p scraa-ui

```

*(Note: If building via GitHub Actions, ensure `GEMINI_API_KEY` is set in your repository's Actions Secrets).*

**3. Run the application**

```bash
cargo run --release -p scraa-ui

```

The first build compiles Slint's UI compiler and all dependencies — this takes 1–2 minutes. Subsequent builds are fast.

**4. The app opens immediately.** No login, no setup wizard. Click any disruption preset at the bottom to run your first analysis.

---

## Application Walkthrough

### Header Bar

```
SCRAA   Supply Chain Resilience Agent          📡 Monitoring • 14:32 UTC    ● Analysis complete

```

| Element | What it shows |
| --- | --- |
| **📡 Monitoring** | Live news monitor status. Updates to "Checking..." every 5 minutes while polling GDELT |
| **Status dot** | Yellow = agent running an analysis. Green = last analysis complete. Grey = idle |
| **Status text** | Current agent pipeline stage or last completion message |

If the news monitor detects a supply chain threat with confidence ≥ 70%, an amber alert band appears below the header with the headline. You can click **Analyze** to run the full agent on it, or **✕** to dismiss it.

---

### Tab 0 — Risk Dashboard

This is your main operational view after an analysis runs.

#### KPI Cards (top row)

```
┌─────────────┐  ┌─────────────┐  ┌────────────────┐  ┌─────────────────┐
│  RISK SCORE │  │ DAYS AT RISK│  │ REVENUE AT RISK│  │ SUPPLIER HEALTH │
│    82/100   │  │     14      │  │   EUR 47,600   │  │      74%        │
│             │  │             │  │                │  │    At Risk      │
└─────────────┘  └─────────────┘  └────────────────┘  └─────────────────┘

```

| Card | What it means |
| --- | --- |
| **Risk Score** | 0–100 overall risk rating assigned by the AI, combining stock runway, sole-source exposure, disruption severity, and company risk appetite. Red ≥ 75, orange ≥ 50, green otherwise |
| **Days at Risk** | How many production days will be affected if the disruption lasts as estimated and no action is taken. Calculated as: `disruption_duration − min_days_of_stock_remaining` |
| **Revenue at Risk** | Estimated revenue exposure: `daily_consumption × unit_cost × production_days_at_risk` across all affected components |
| **Supplier Health** | Average reliability score (0–100%) across all affected suppliers, sourced from their historical performance records |

#### ERP Inventory Signals

A live read of all components in your inventory, colour-coded by stock health. Red "REORDER" badges appear when days remaining ≤ safety stock thresholds.

#### Affected Suppliers

Cards for suppliers whose shipping routes pass through the disruption zone. Suppliers with a red border are **sole-source** — meaning there is no qualified alternative supplier for their components.

#### Buffer Stock Strategy

Recommended additional stock to purchase per affected component to bridge through the disruption, complete with calculated costs and urgency levels.

#### AI Analysis

A plain-English explanation from the AI detailing why it assigned the risk score and what the key exposures are.

---

### Tab 1 — Scenarios

#### Trade-off Simulation

Three interactive sliders let you reprioritise scenarios in real time:

| Weight | What it prioritises |
| --- | --- |
| **Cost Priority** | Favours scenarios with lower total expenditure |
| **Speed Priority** | Favours scenarios that minimise delay days |
| **Service Priority** | Favours scenarios with the least customer-visible impact |

Each scenario's **Utility Score** (0–100) updates instantly when you adjust weights. Scenarios are re-ranked from highest to lowest utility.

#### Scenario Cards

Each card shows one mitigation option the AI generated, including cost estimates, delay days, SLA impacts, and an indicator marking the AI's current recommendation.

---

### Tab 2 — Actions

#### Human-in-the-Loop Boundaries

A configurable three-zone bar that determines which actions require human approval:

```
│◀────────── Auto-Approve ──────────▶│◀── Require Approval ──▶│◀── Escalate ──▶│
│                 0–30               │          30–75          │     75–100     │

```

| Zone | Behaviour |
| --- | --- |
| **Auto-Approve** (green) | Actions generated when risk score falls below this threshold are automatically approved. |
| **Require Approval** (amber) | Actions stay as Proposed and wait for you to click Approve or Reject. |
| **Escalate** (red) | When risk score exceeds this threshold, an Escalation action is added requiring senior management review. |

Adjust the thresholds using the − / + controls. Defaults are 30 (auto-approve below) and 75 (escalate above).

#### Action Cards

Displays actionable tasks (e.g., `email`, `purchase_order`, `route_change`). You can click **View** to inspect and edit the exact payload (e.g., an email draft or PO data) before deciding to Approve or Reject it.

---

### Tab 3 — Reasoning Trace

Full audit trail of the AI's decision-making process. One card per pipeline step, displaying the execution time, confidence rating, input context, output summary, and the verbatim raw LLM response. This ensures all decisions are highly explainable and auditable.

---

### Tab 4 — History

All previous analysis runs, persisted to a local SQLite database (`scraa_data.db`). Survives application restarts and displays insights on your most common risk profiles and most frequently flagged suppliers.

---

### Tab 5 — SC Graph

Visualizes your entire supply chain dependency map in a live, interactive graph architecture.

| Layer | What it shows |
| --- | --- |
| **Suppliers** | Left column, displays all active suppliers (e.g., ShenZhen MicroElec), origin countries, and sole-source statuses. |
| **Components** | Middle column, maps exact parts (e.g., MCU-3200, PWR-IC-500) directly to their suppliers. |
| **Product Lines** | Right column, ties components into final products (e.g., ADAS ECU, BMS, EPS Controller). |

**Live Disruption Overlays:** When an analysis runs, the graph dynamically updates to highlight disrupted nodes and severed connections in red. This provides an instant visual understanding of a disruption's blast radius across your entire product portfolio.

---

### Bottom Bar — Disruption Presets

Pre-configured disruption scenarios that load instantly without requiring real news data. Useful for demonstrations, training, and testing.

---

## Field Reference

### Supplier Fields

| Field | Type | Description |
| --- | --- | --- |
| `id` | String | Internal identifier (e.g. `SUP-001`) |
| `name` | String | Company name |
| `country` | String | Country of origin |
| `components` | List | Part numbers sourced from this supplier |
| `lead_time_days` | Integer | Days from purchase order to delivery under normal conditions |
| `contract_type` | String | Nature of the commercial relationship |
| `reliability_score` | 0.0–1.0 | Historical on-time delivery and quality score |
| `is_sole_source` | Boolean | True if no qualified alternative exists for any of their components |
| `shipping_routes` | List | Named routes with geographic waypoints, transit days, and cost factor |

### Inventory Fields

| Field | Type | Description |
| --- | --- | --- |
| `component_id` | String | Part number |
| `component_name` | String | Human-readable part description |
| `current_stock` | Integer | Units currently on hand |
| `daily_consumption` | Integer | Units consumed per production day |
| `safety_stock_days` | Integer | Minimum buffer the company wants to maintain at all times |
| `unit_cost_eur` | Float | Cost per unit in EUR, used for financial exposure calculations |
| `supplier_ids` | List | Which suppliers can provide this component |

---

## Mock Data Reference

The application ships with a pre-configured global supply chain encompassing multiple regional branches to demonstrate the platform's multi-tier handling.

### Companies

1. **Precision AutoTech GmbH** (Germany, Automotive Parts, €85M Revenue)
2. **Penang Motion Controls Sdn Bhd** (Malaysia, Industrial Electronics, €42M Revenue)

### Regional Suppliers & Logistics

The agent evaluates highly complex routing spanning multiple global zones:

* **German Inbound:** Suppliers from China, Taiwan, Slovakia, and South Korea routing through the Red Sea, Suez Canal, and Central European road freight.
* **Malaysian Inbound:** Suppliers from the United States, China, Taiwan, and local Malaysian facilities routing through the Pacific Ocean and Strait of Malacca.

### Preset Disruption Scenarios

The built-in intelligence can interpret cascading effects across different geographies:

* **Red Sea Crisis** — Critical multi-supplier failure. Routes through the Suez Canal are halted, severing 75% of Precision AutoTech's Asian supply base simultaneously.
* **Taiwan Strait Blockade** — Geopolitical risk impacting power ICs and sensors from Taiwan. Evaluates Pacific rerouting scenarios.
* **Rotterdam Strike** — Logistics bottleneck affecting all Asian imports to Germany, requiring alternate rail/port diversion.
* **Supplier Insolvency** — Immediate, total loss of a sole-source supplier in China with zero notice, generating mandatory escalations.
* **US Upstream Tariff Shock** — Evaluates cost-spikes and compliance friction for the Malaysian branch importing American FPGAs.
* **Monsoon Flooding** — Regional natural disaster evaluating both inbound and outbound capacity reductions simultaneously in Penang.

---

## Configuration

### API Key

Set `GEMINI_API_KEY` as an environment variable *during the compile step*. It is hard-coded into the resulting binary and never logged or stored in the database.

### HITL Thresholds

Adjustable at runtime in the Actions tab without restarting the application:

| Setting | Default | Effect |
| --- | --- | --- |
| Auto-approve below | **30** | Actions from analyses with risk < 30 are automatically approved |
| Escalate above | **75** | Analyses with risk > 75 automatically add a mandatory escalation action |

### Database

Analysis history is persisted to `scraa_data.db` (SQLite, WAL mode) in the directory from which the application is launched. To start fresh, simply delete this file.

### News Monitor

The GDELT news monitor polls every **5 minutes** with a **confidence threshold of 0.70**. Headlines classified by the AI with confidence below 70% are silently discarded.

---
