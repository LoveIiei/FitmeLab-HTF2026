use std::sync::{Arc, RwLock};

use crate::models::*;

#[derive(Debug)]
pub struct AppState {
    pub company: Company,
    pub suppliers: Vec<Supplier>,
    pub inventory: Vec<InventoryItem>,
    pub disruptions: Vec<Disruption>,
    pub risk_assessments: Vec<RiskAssessment>,
    pub mitigation_plans: Vec<MitigationPlan>,
    pub actions: Vec<PlannedAction>,
    pub reasoning_trace: Vec<ReasoningStep>,
    pub memory: Vec<MemoryEntry>,
    pub hitl_thresholds: HitlThresholds,
}

pub type SharedState = Arc<RwLock<AppState>>;

impl AppState {
    pub fn new(company: Company, suppliers: Vec<Supplier>, inventory: Vec<InventoryItem>) -> Self {
        Self {
            company,
            suppliers,
            inventory,
            disruptions: Vec::new(),
            risk_assessments: Vec::new(),
            mitigation_plans: Vec::new(),
            actions: Vec::new(),
            reasoning_trace: Vec::new(),
            memory: Vec::new(),
            hitl_thresholds: HitlThresholds::default(),
        }
    }

    pub fn into_shared(self) -> SharedState {
        Arc::new(RwLock::new(self))
    }
}
