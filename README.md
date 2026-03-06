# SCRAA — Supply Chain Resilience Autonomous Agent

SCRAA is a desktop intelligence platform that monitors global supply chain disruptions, automatically assesses their financial and operational impact, and generates prioritised mitigation actions — all with a human-in-the-loop approval layer before anything is executed.

Built in Rust, powered by Google Gemini 2.5 Flash, and shipped as a single native binary with a dark-themed GUI.

---

## Table of Contents

1. [Who Is This For](#who-is-this-for)
2. [What Problem Does It Solve](#what-problem-does-it-solve)
3. [How It Works](#how-it-works)
4. [Prerequisites](#prerequisites)
5. [Installation & Running](#installation--running)
6. [Application Walkthrough](#application-walkthrough)
   - [Header Bar](#header-bar)
   - [Tab 0 — Risk Dashboard](#tab-0--risk-dashboard)
   - [Tab 1 — Scenarios](#tab-1--scenarios)
   - [Tab 2 — Actions](#tab-2--actions)
   - [Tab 3 — Reasoning Trace](#tab-3--reasoning-trace)
   - [Tab 4 — History](#tab-4--history)
   - [Bottom Bar — Disruption Presets](#bottom-bar--disruption-presets)
7. [Field Reference](#field-reference)
8. [Mock Data Reference](#mock-data-reference)
9. [Configuration](#configuration)
10. [Architecture](#architecture)

---

## Who Is This For

| Audience | What they get from SCRAA |
|---|---|
| **Supply Chain Managers** | Instant impact assessment when a disruption is detected — no spreadsheets, no waiting for analysts |
| **Procurement Teams** | Specific, ranked actions to take (contact suppliers, re-route shipments, build buffer stock) with cost estimates |
| **Finance / Risk Officers** | Revenue-at-risk figures, supplier health scores, and buffer stock cost projections in one dashboard |
| **IT / Engineers** | A fully auditable agent pipeline: every AI decision is traceable, every prompt and response logged |
| **Senior Management** | Auto-escalation when risk exceeds configurable thresholds; full decision transparency |

---

## What Problem Does It Solve

Modern supply chains span continents. When the Red Sea closes, a Korean port floods, or a key supplier files for insolvency, procurement teams face three painful hours of manual work just to answer: *"How bad is this for us, and what do we do first?"*

SCRAA compresses that analysis from hours to minutes by:

- **Automatically mapping** which of your suppliers are exposed to a disruption based on their shipping routes and waypoints
- **Calculating** exact inventory runway (days of stock remaining) per component before a production stoppage
- **Generating** 3–5 prioritised mitigation scenarios with cost, delay, and service-level trade-offs
- **Producing** ready-to-execute actions — supplier emails, purchase orders, route change directives — and routing them through your approval thresholds before anything leaves the building
- **Watching the news 24/7** via GDELT's public news API, classifying headlines with AI, and alerting you the moment a supply chain threat appears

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
|---|---|
| **Rust** (stable ≥ 1.78) | Install via [rustup.rs](https://rustup.rs) |
| **Google Gemini API key** | Free tier available at [Google AI Studio](https://aistudio.google.com) |
| A Linux / macOS / Windows desktop | Slint renders natively on all three |

No database server, no Docker, no external services beyond the Gemini API.

---

## Installation & Running

**1. Clone the repository**

```bash
git clone <repo-url>
cd hackthon
```

**2. Provide your Gemini API key**

Either export it as an environment variable:

```bash
export GEMINI_API_KEY=your_key_here
```

Or create a `.env` file in the project root:

```
GEMINI_API_KEY=your_key_here
```

**3. Build and run**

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
|---|---|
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
|---|---|
| **Risk Score** | 0–100 overall risk rating assigned by the AI, combining stock runway, sole-source exposure, disruption severity, and company risk appetite. Red ≥ 75, orange ≥ 50, green otherwise |
| **Days at Risk** | How many production days will be affected if the disruption lasts as estimated and no action is taken. Calculated as: `disruption_duration − min_days_of_stock_remaining` |
| **Revenue at Risk** | Estimated revenue exposure: `daily_consumption × unit_cost × production_days_at_risk` across all affected components |
| **Supplier Health** | Average reliability score (0–100%) across all affected suppliers, sourced from their historical performance records |

#### ERP Inventory Signals

A live read of all 8 components in your inventory, colour-coded by stock health:

| Column | Meaning |
|---|---|
| **Component** | Component name. Orange = supplier exposed to current disruption |
| **Stock** | Current units on hand |
| **Use/Day** | Daily consumption rate in units |
| **Days Remaining** | `current_stock ÷ daily_consumption`. Bar fills green → orange → red as days decrease |
| **Status** | `healthy` = days > 2× safety stock. `warning` = days ≤ 2× safety stock. `critical` = days ≤ safety stock |
| **Reorder** | Red "REORDER" badge appears when days remaining ≤ safety stock threshold |

#### Affected Suppliers

One card per supplier whose shipping routes pass through the disruption zone. Suppliers with a red border are **sole-source** — there is no qualified alternative supplier for their components.

| Field | Meaning |
|---|---|
| **Supplier name** | Supplier's company name |
| **Components** | Which of your part numbers they supply that are now at risk |
| **Stock Days** | Minimum days of stock across their components. Red if < 30 days |
| **Impact** | `Critical` = sole-source + stock < 45 days. `High` = stock < 30 days. `Medium` = other |
| **Health bar** | Supplier's historical reliability score. Green ≥ 90%, orange ≥ 70%, red otherwise |
| **SOLE SOURCE** | Badge shown when this is the only qualified supplier for a component — highest risk factor |

#### Buffer Stock Strategy

Recommended additional stock to purchase per affected component to bridge through the disruption:

| Column | Meaning |
|---|---|
| **Current** | Days of stock on hand today |
| **Needed** | `disruption_duration + supplier_lead_time + safety_stock_days` — total coverage required |
| **Deficit bar** | Green fill = current stock. Outline = needed stock. Gap = the shortfall |
| **-Xd / OK** | Number of days you are short, or "OK" if current stock is sufficient |
| **Cost to Fill** | `deficit_units × unit_cost_EUR` — how much it costs to close the gap |
| **Urgency** | `critical` (deficit > 30d), `high` (> 14d), `medium` (> 0d), `low` (no deficit) |

#### AI Analysis

A 3–4 sentence plain-English explanation from the AI of why it assigned the risk score and what the key exposures are.

---

### Tab 1 — Scenarios

#### Trade-off Simulation

Three interactive sliders (1–10) let you reprioritise scenarios in real time:

| Weight | What it prioritises |
|---|---|
| **Cost Priority** | Favours scenarios with lower total expenditure |
| **Speed Priority** | Favours scenarios that minimise delay days |
| **Service Priority** | Favours scenarios with the least customer-visible impact |

Each scenario's **Utility Score** (0–100) updates instantly when you adjust weights. Scenarios are re-ranked from highest to lowest utility.

#### Scenario Cards

Each card shows one mitigation option the AI generated:

| Field | Meaning |
|---|---|
| **RECOMMENDED** | The scenario the AI recommends given the current context |
| **Score badge** | Utility score under current weights. Green ≥ 70, orange ≥ 40, red otherwise |
| **Cost** | Estimated total cost in EUR to execute this scenario |
| **Delay** | Additional lead-time days this scenario adds to your supply chain |
| **SLA Impact** | Plain-English description of customer-facing impact |
| **Utility bar** | Visual representation of the current trade-off score |

---

### Tab 2 — Actions

#### Human-in-the-Loop Boundaries

A configurable three-zone bar that determines which actions require human approval:

```
│◀────────── Auto-Approve ──────────▶│◀── Require Approval ──▶│◀── Escalate ──▶│
│                 0–30               │          30–75          │     75–100     │
```

| Zone | Behaviour |
|---|---|
| **Auto-Approve** (green) | Actions generated when risk score falls below this threshold are automatically set to Approved — no human sign-off needed |
| **Require Approval** (amber) | Actions stay as Proposed and wait for you to click Approve or Reject |
| **Escalate** (red) | When risk score exceeds this threshold, an additional Escalation action is automatically added requiring senior management review |

Adjust the thresholds using the − / + controls. Defaults are 30 (auto-approve below) and 75 (escalate above).

#### Action Cards

One card per recommended action:

| Field | Meaning |
|---|---|
| **Priority badge** | `critical` (red), `high` (orange), `medium` / `low` (grey) |
| **Type badge** | `email`, `purchase_order`, `route_change`, `buffer_stock`, or `escalation` |
| **Title** | Short name of the action |
| **Target** | Who or what the action is directed at (supplier, logistics provider, management committee) |
| **Detail** | Full description of what needs to happen and why |
| **Approve / Reject** | Shown only for `Proposed` actions. Click to update status |
| **APPROVED / REJECTED** | Status badge shown for actions that have already been decided |

---

### Tab 3 — Reasoning Trace

Full audit trail of the AI's decision-making process. One card per pipeline step:

| Field | Meaning |
|---|---|
| **Step number** | Sequential stage in the pipeline (1 = Perception, 2 = Risk, 3 = Planning, 4 = Actions) |
| **Layer** | Pipeline layer name |
| **Confidence** | AI's self-reported confidence in its output (0–100%) |
| **Duration** | Wall-clock time for this step including the API call |
| **Input** | Summary of what data was fed into this step |
| **Output** | Summary of what this step concluded |
| **LLM Response** | Verbatim summary extracted from the AI's response |

This tab is primarily for compliance, auditing, and debugging. Every decision the AI made is traceable here.

---

### Tab 4 — History

All previous analysis runs, persisted to a local SQLite database (`scraa_data.db`). Survives application restarts.

| Field | Meaning |
|---|---|
| **Disruption title** | Name of the disruption that was analysed |
| **Timestamp** | UTC time the analysis was completed |
| **Type** | Disruption category |
| **Risk** | Overall risk score from that run |
| **Actions** | Number of actions generated |
| **Rec** | Name of the scenario the AI recommended |

---

### Bottom Bar — Disruption Presets

Five pre-configured disruption scenarios that load instantly without requiring real news data. Useful for demonstrations, training, and testing. Cards are disabled (greyed out) while an analysis is in progress.

| Preset | Type | Severity |
|---|---|---|
| **Red Sea Crisis** | Geopolitical | Critical |
| **Taiwan Strait** | Geopolitical | Critical |
| **Rotterdam Strike** | Logistics | High |
| **Korea Earthquake** | Natural Disaster | High |
| **Supplier Insolvency** | Supplier Failure | Critical |

---

## Field Reference

### Supplier Fields

| Field | Type | Description |
|---|---|---|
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
|---|---|---|
| `component_id` | String | Part number |
| `component_name` | String | Human-readable part description |
| `current_stock` | Integer | Units currently on hand |
| `daily_consumption` | Integer | Units consumed per production day |
| `safety_stock_days` | Integer | Minimum buffer the company wants to maintain at all times |
| `unit_cost_eur` | Float | Cost per unit in EUR, used for financial exposure calculations |
| `supplier_ids` | List | Which suppliers can provide this component |

### Risk Score Interpretation

| Score | Colour | Meaning |
|---|---|---|
| 0–29 | Green | Low risk — disruption has minimal operational impact |
| 30–49 | Green | Moderate risk — monitor closely, some mitigations advisable |
| 50–74 | Orange | High risk — active mitigation required |
| 75–100 | Red | Critical — immediate escalation and executive involvement required |

---

## Mock Data Reference

The application ships with a pre-configured company and supply chain to demonstrate all features without needing live data.

### Company: Precision AutoTech GmbH

```
Name:          Precision AutoTech GmbH
Country:       Germany
Industry:      Automotive Parts
Annual Revenue: EUR 85,000,000
Risk Appetite: Low
Product Lines: Advanced Driver Assistance ECUs
               Electric Power Steering Controllers
               Battery Management Systems
```

### Suppliers

| ID | Supplier | Country | Components | Lead Time | Sole Source |
|---|---|---|---|---|---|
| SUP-001 | ShenZhen MicroElec Co. | China | MCU-3200, ASIC-700 | 45 days | Yes (MCU-3200) |
| SUP-002 | Taiwan Semi Supply Ltd. | Taiwan | PWR-IC-500, MOSFET-200N | 35 days | No |
| SUP-003 | Bratislava Electronics s.r.o. | Slovakia | PCB-ASM-100, PCB-ASM-200 | 10 days | No |
| SUP-004 | Seoul Precision Chips Inc. | South Korea | MEMS-ACC-50, MEMS-GYRO-30 | 40 days | Yes (MEMS sensors) |

**Shipping routes:** SUP-001, SUP-002, and SUP-004 all route through the **Red Sea / Suez Canal**. A Red Sea closure therefore exposes 75% of the supplier base simultaneously. SUP-003 ships by road freight through Central Europe and is unaffected by maritime disruptions.

### Inventory

| Component | Description | Stock | Use/Day | Days on Hand | Safety Stock |
|---|---|---|---|---|---|
| MCU-3200 | Automotive Microcontroller | 3,000 units | 100/day | **30 days** | 14 days |
| ASIC-700 | Application-Specific IC | 2,000 units | 50/day | **40 days** | 14 days |
| PWR-IC-500 | Power Management IC | 5,000 units | 80/day | **62 days** | 14 days |
| MOSFET-200N | N-Channel MOSFET 200V | 8,000 units | 120/day | **66 days** | 14 days |
| PCB-ASM-100 | PCB Assembly Type 100 | 1,500 units | 60/day | **25 days** | 7 days |
| PCB-ASM-200 | PCB Assembly Type 200 | 1,200 units | 40/day | **30 days** | 7 days |
| MEMS-ACC-50 | MEMS Accelerometer 50g | 4,000 units | 70/day | **57 days** | 14 days |
| MEMS-GYRO-30 | MEMS Gyroscope 30°/s | 3,500 units | 60/day | **58 days** | 14 days |

**Critical observation:** MCU-3200 has only 30 days of stock from SUP-001 (sole source, 45-day lead time). Any disruption lasting longer than 30 days causes a production stoppage with no recovery path without emergency sourcing.

### Preset Disruption Scenarios

**Red Sea Crisis** — The highest-impact scenario. SUP-001, SUP-002, and SUP-004 all route through the Red Sea. With a 3–6 month closure, all three lose their primary shipping lane simultaneously. The AI typically returns risk scores of 80–90 and recommends Cape of Good Hope rerouting combined with emergency buffer stock procurement.

**Taiwan Strait** — Affects SUP-002 (Taiwan Semi Supply). Blocks Power ICs and MOSFETs. PWR-IC-500 and MOSFET-200N have 62 and 66 days of stock respectively, giving more response time. Risk scores typically 65–80.

**Rotterdam Strike** — Affects all three Asian suppliers simultaneously since Rotterdam is their European entry point. However, it is typically shorter in duration (4 weeks) and Hamburg/Antwerp alternatives exist. Risk scores typically 60–75.

**Korea Earthquake** — Exclusively affects SUP-004 (sole source for MEMS sensors). MEMS-ACC-50 and MEMS-GYRO-30 have 57–58 days of stock with a 40-day lead time and 3–4 week port closure, creating a very tight window. Risk scores typically 70–85.

**Supplier Insolvency** — Most severe scenario. SUP-001 files for insolvency immediately, halting all shipments with zero notice. MCU-3200 (sole-sourced, 30 days stock, 45-day lead time) faces immediate production stoppage risk. No alternative supplier exists. Risk scores typically 90–100 with mandatory escalation.

---

## Configuration

### API Key

Set `GEMINI_API_KEY` as an environment variable or in a `.env` file in the project directory. The key is never logged or stored in the database.

### HITL Thresholds

Adjustable at runtime in the Actions tab without restarting the application:

| Setting | Default | Effect |
|---|---|---|
| Auto-approve below | **30** | Actions from analyses with risk < 30 are automatically approved |
| Escalate above | **75** | Analyses with risk > 75 automatically add a mandatory escalation action |

### Database

Analysis history is persisted to `scraa_data.db` (SQLite, WAL mode) in the directory from which the application is launched. To start fresh, delete this file. The application runs normally without it — history simply will not persist.

### News Monitor

The GDELT news monitor polls every **5 minutes** with a **confidence threshold of 0.70**. Headlines classified by the AI with confidence below 70% are silently discarded. Only headlines the AI believes represent a genuine supply chain disruption trigger the alert band.

---

## Architecture

```
hackthon/
├── crates/
│   ├── core/                        # Business logic (no UI dependency)
│   │   └── src/
│   │       ├── agent/
│   │       │   ├── mod.rs           # Orchestrator: runs the 5-layer pipeline
│   │       │   ├── perception.rs    # Layer 1: supplier/route matching + LLM classification
│   │       │   ├── risk.rs          # Layer 2: deterministic calculations + LLM scoring
│   │       │   ├── planning.rs      # Layer 3: mitigation scenario generation
│   │       │   ├── action.rs        # Layer 4: concrete action generation
│   │       │   ├── memory.rs        # Layer 5: memory entry creation
│   │       │   └── transparency.rs  # Reasoning step helpers
│   │       ├── gemini.rs            # Gemini 2.5 Flash API client (typed + raw)
│   │       ├── models.rs            # All domain types (Supplier, Inventory, Risk, etc.)
│   │       ├── mock_data.rs         # Pre-built company, suppliers, inventory, disruptions
│   │       ├── news_monitor.rs      # GDELT polling + Gemini headline classification
│   │       ├── persistence.rs       # SQLite read/write (WAL mode, parameterised queries)
│   │       └── state.rs             # Shared app state (Arc<RwLock<AppState>>)
│   │
│   └── ui/                          # GUI layer
│       ├── src/main.rs              # Tokio runtime, event wiring, UI callbacks
│       └── ui/main.slint            # Slint declarative UI definition
│
└── Cargo.toml                       # Workspace manifest
```

### Key Technology Choices

| Component | Technology | Reason |
|---|---|---|
| Language | Rust | Memory safety, zero-cost abstractions, single-binary deployment |
| GUI | Slint 1.13 | Native rendering, declarative UI, no Electron/WebView overhead |
| Async runtime | Tokio | Agent pipeline runs concurrently without blocking the UI thread |
| AI | Gemini 2.5 Flash | Low latency, strong JSON mode reliability, free tier available |
| Database | SQLite (rusqlite, bundled) | Zero-dependency persistence, WAL mode for concurrent read/write |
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

The UI thread never blocks. The agent and news monitor run in Tokio tasks and communicate back via an unbounded mpsc channel. The 50ms timer drains the channel and updates Slint properties on the main thread.
