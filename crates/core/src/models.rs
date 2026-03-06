use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Company ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Company {
    pub name: String,
    pub country: String,
    pub industry: String,
    pub revenue_eur: f64,
    pub risk_appetite: RiskAppetite,
    pub critical_product_lines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RiskAppetite {
    Low,
    Medium,
    High,
}

// ── Supplier ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Supplier {
    pub id: String,
    pub name: String,
    pub country: String,
    pub components: Vec<String>,
    pub lead_time_days: u32,
    pub contract_type: String,
    pub reliability_score: f64,
    pub is_sole_source: bool,
    pub shipping_routes: Vec<ShippingRoute>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShippingRoute {
    pub description: String,
    pub waypoints: Vec<String>,
    pub transit_days: u32,
    pub cost_factor: f64,
}

// ── Inventory ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub component_id: String,
    pub component_name: String,
    pub current_stock: u32,
    pub daily_consumption: u32,
    pub safety_stock_days: u32,
    pub unit_cost_eur: f64,
    pub supplier_ids: Vec<String>,
}

impl InventoryItem {
    pub fn days_of_stock(&self) -> u32 {
        if self.daily_consumption == 0 {
            return u32::MAX;
        }
        self.current_stock / self.daily_consumption
    }
}

// ── Disruption ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Disruption {
    pub id: String,
    pub title: String,
    pub disruption_type: DisruptionType,
    pub affected_regions: Vec<String>,
    pub severity: Severity,
    pub detected_at: DateTime<Utc>,
    pub source: String,
    pub raw_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DisruptionType {
    Geopolitical,
    NaturalDisaster,
    SupplierFailure,
    Logistics,
    Regulatory,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

// ── Risk Assessment ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub disruption_id: String,
    pub disruption_probability: f64,
    pub affected_suppliers: Vec<AffectedSupplier>,
    pub production_days_at_risk: u32,
    pub revenue_at_risk_eur: f64,
    pub overall_risk_score: u32,
    pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedSupplier {
    pub supplier_id: String,
    pub supplier_name: String,
    pub components_at_risk: Vec<String>,
    pub days_of_stock_remaining: u32,
    pub is_sole_source: bool,
    pub impact_level: String,
    #[serde(default)]
    pub reliability_score: f64,
}

// ── Mitigation ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MitigationPlan {
    pub disruption_id: String,
    pub scenarios: Vec<MitigationScenario>,
    pub recommended_scenario_id: String,
    pub reasoning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MitigationScenario {
    pub id: String,
    pub name: String,
    pub description: String,
    pub actions: Vec<String>,
    pub estimated_cost_eur: f64,
    pub estimated_delay_days: u32,
    pub service_level_impact: String,
}

// ── Actions ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedAction {
    pub id: String,
    pub action_type: ActionType,
    pub priority: Priority,
    pub status: ActionStatus,
    pub title: String,
    pub detail: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    Email,
    PurchaseOrder,
    RouteChange,
    BufferStock,
    Escalation,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ActionStatus {
    Proposed,
    Approved,
    Rejected,
    Executed,
}

// ── Reasoning Trace ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningStep {
    pub step_number: u32,
    pub layer: String,
    pub input_summary: String,
    pub output_summary: String,
    pub llm_prompt: String,
    pub llm_response: String,
    pub confidence: f64,
    pub duration_ms: u64,
}

// ── Memory ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub disruption_summary: String,
    pub mitigation_chosen: String,
    pub outcome: String,
    pub lessons_learned: Vec<String>,
}

impl Default for MemoryEntry {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            disruption_summary: String::new(),
            mitigation_chosen: String::new(),
            outcome: String::new(),
            lessons_learned: Vec::new(),
        }
    }
}

// ── ERP Signals ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErpSignal {
    pub component_id: String,
    pub component_name: String,
    pub current_stock: u32,
    pub daily_consumption: u32,
    pub days_of_stock: u32,
    pub safety_stock_days: u32,
    pub status: String,         // "healthy" | "warning" | "critical"
    pub reorder_needed: bool,
    pub is_affected: bool,      // true if component's supplier is in affected list
}

// ── Buffer Stock Strategy ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BufferRecommendation {
    pub component_id: String,
    pub component_name: String,
    pub current_days: u32,
    pub recommended_days: u32,
    pub deficit_days: i32,
    pub deficit_units: i32,
    pub cost_to_fill_eur: f64,
    pub urgency: String,  // "critical" | "high" | "medium" | "low"
}

// ── Supplier Reallocation ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplierReallocationOption {
    pub component_id: String,
    pub component_name: String,
    pub affected_supplier: String,
    pub is_sole_source: bool,
    pub alternative_name: String,
    pub alternative_type: String,  // "Spot Market" | "Internal Qualification" | "Emergency Qualification"
    pub lead_time_delta_days: i32,
    pub cost_premium_pct: f64,
    pub feasibility: String,       // "Immediate" | "2-4 weeks" | "60-90 days"
    pub recommendation: String,
}

// ── Responsible AI / Bias Validation ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiasCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiasValidation {
    pub geo_concentration_pct: f64,
    pub sole_source_count: u32,
    pub total_suppliers: u32,
    pub avg_confidence: f64,
    pub checks: Vec<BiasCheck>,
}

// ── Human-in-the-Loop Thresholds ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitlThresholds {
    pub auto_approve_below: u32,
    pub escalate_above: u32,
}

impl Default for HitlThresholds {
    fn default() -> Self {
        Self {
            auto_approve_below: 30,
            escalate_above: 75,
        }
    }
}
