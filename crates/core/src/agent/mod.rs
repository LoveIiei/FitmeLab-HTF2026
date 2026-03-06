pub mod action;
pub mod memory;
pub mod perception;
pub mod planning;
pub mod risk;
pub mod transparency;

use std::collections::{HashMap, HashSet};
use chrono::Utc;
use tokio::sync::mpsc;
use crate::gemini::GeminiClient;
use crate::models::*;
use crate::persistence::{AnalysisRun, new_run_id};
use crate::state::SharedState;
use uuid::Uuid;

/// Events sent from the agent to the UI
#[derive(Debug, Clone)]
pub enum UiEvent {
    AgentStatusChanged(String),
    ReasoningStepAdded(ReasoningStep),
    RiskAssessmentReady(RiskAssessment),
    MitigationPlanReady(MitigationPlan),
    ActionProposed(PlannedAction),
    MemoryUpdated(MemoryEntry),
    AgentError(String),
    AgentComplete,
    RunSaved(AnalysisRun),
    NewsMonitorStatus(String),
    NewsDisruptionDetected(Disruption, String),
    ErpSignalsReady(Vec<ErpSignal>),
    BufferRecommendationsReady(Vec<BufferRecommendation>),
    SupplierReallocationReady(Vec<SupplierReallocationOption>),
    BiasValidationReady(BiasValidation),
}

pub struct AgentOrchestrator {
    gemini: GeminiClient,
    state: SharedState,
    ui_tx: mpsc::UnboundedSender<UiEvent>,
}

impl AgentOrchestrator {
    pub fn new(
        gemini: GeminiClient,
        state: SharedState,
        ui_tx: mpsc::UnboundedSender<UiEvent>,
    ) -> Self {
        Self {
            gemini,
            state,
            ui_tx,
        }
    }

    fn send(&self, event: UiEvent) {
        let _ = self.ui_tx.send(event);
    }

    fn apply_hitl_thresholds(
        actions: &mut Vec<PlannedAction>,
        risk_score: u32,
        thresholds: &HitlThresholds,
    ) {
        if risk_score < thresholds.auto_approve_below {
            // Low risk: auto-approve all actions
            for action in actions.iter_mut() {
                action.status = ActionStatus::Approved;
            }
        } else if risk_score > thresholds.escalate_above {
            // High risk: add auto-escalation action if none exists
            let has_escalation = actions
                .iter()
                .any(|a| a.action_type == ActionType::Escalation);
            if !has_escalation {
                actions.push(PlannedAction {
                    id: Uuid::new_v4().to_string(),
                    action_type: ActionType::Escalation,
                    priority: Priority::Critical,
                    status: ActionStatus::Proposed,
                    title: "Auto-Escalation: Risk exceeds threshold".into(),
                    detail: format!(
                        "Risk score {} exceeds escalation threshold of {}. \
                         Requires senior management review before proceeding.",
                        risk_score, thresholds.escalate_above
                    ),
                    target: "Senior Management / Risk Committee".into(),
                });
            }
        }
        // Middle zone: actions remain Proposed (require manual approval)
    }

    pub async fn process_disruption(&self, disruption: Disruption) {
        let mut step_counter: u32 = 0;

        // Read state
        let (suppliers, inventory, company) = {
            let state = self.state.read().unwrap_or_else(|e| e.into_inner());
            (
                state.suppliers.clone(),
                state.inventory.clone(),
                state.company.clone(),
            )
        };

        // ── Layer 1: Perception ──
        self.send(UiEvent::AgentStatusChanged(
            "Analyzing disruption...".into(),
        ));
        step_counter += 1;

        let perception = match perception::analyze_disruption(
            &self.gemini,
            &disruption,
            &suppliers,
            step_counter,
        )
        .await
        {
            Ok(p) => {
                self.send(UiEvent::ReasoningStepAdded(p.reasoning_step.clone()));
                {
                    let mut state = self.state.write().unwrap_or_else(|e| e.into_inner());
                    state.reasoning_trace.push(p.reasoning_step.clone());
                }
                p
            }
            Err(e) => {
                self.send(UiEvent::AgentError(format!("Perception failed: {e}")));
                return;
            }
        };

        // ── Layer 2: Risk Assessment ──
        self.send(UiEvent::AgentStatusChanged("Assessing risk...".into()));
        step_counter += 1;

        let risk_assessment = match risk::assess_risk(
            &self.gemini,
            &disruption,
            &perception,
            &suppliers,
            &inventory,
            &company,
            step_counter,
        )
        .await
        {
            Ok((assessment, step)) => {
                self.send(UiEvent::ReasoningStepAdded(step.clone()));
                self.send(UiEvent::RiskAssessmentReady(assessment.clone()));
                {
                    let mut state = self.state.write().unwrap_or_else(|e| e.into_inner());
                    state.reasoning_trace.push(step);
                    state.risk_assessments.push(assessment.clone());
                }
                assessment
            }
            Err(e) => {
                self.send(UiEvent::AgentError(format!("Risk assessment failed: {e}")));
                return;
            }
        };

        // ── ERP Signals (computed after risk assessment) ──
        {
            let affected_supplier_ids: HashSet<&str> = risk_assessment
                .affected_suppliers
                .iter()
                .map(|s| s.supplier_id.as_str())
                .collect();

            let erp_signals: Vec<ErpSignal> = inventory
                .iter()
                .map(|item| {
                    let dos = item.days_of_stock();
                    let dos_clamped = if dos == u32::MAX { 999 } else { dos };
                    let is_affected = item
                        .supplier_ids
                        .iter()
                        .any(|sid| affected_supplier_ids.contains(sid.as_str()));
                    let status = if dos_clamped <= item.safety_stock_days {
                        "critical"
                    } else if dos_clamped <= item.safety_stock_days * 2 {
                        "warning"
                    } else {
                        "healthy"
                    };
                    ErpSignal {
                        component_id: item.component_id.clone(),
                        component_name: item.component_name.clone(),
                        current_stock: item.current_stock,
                        daily_consumption: item.daily_consumption,
                        days_of_stock: dos_clamped,
                        safety_stock_days: item.safety_stock_days,
                        status: status.to_string(),
                        reorder_needed: dos_clamped <= item.safety_stock_days,
                        is_affected,
                    }
                })
                .collect();
            self.send(UiEvent::ErpSignalsReady(erp_signals));
        }

        // ── Buffer Stock Recommendations (for affected components) ──
        {
            let disruption_duration = risk_assessment.production_days_at_risk;
            let mut recs: Vec<BufferRecommendation> = Vec::new();

            let inv_map: HashMap<&str, &InventoryItem> = inventory
                .iter()
                .map(|item| (item.component_id.as_str(), item))
                .collect();

            let supplier_lead_map: HashMap<&str, u32> = suppliers
                .iter()
                .map(|s| (s.id.as_str(), s.lead_time_days))
                .collect();

            for affected in &risk_assessment.affected_suppliers {
                let supplier_lead = supplier_lead_map
                    .get(affected.supplier_id.as_str())
                    .copied()
                    .unwrap_or(30);

                for component_id in &affected.components_at_risk {
                    if let Some(item) = inv_map.get(component_id.as_str()) {
                        let current_days = item.days_of_stock();
                        let current_days = if current_days == u32::MAX { 999 } else { current_days };
                        let recommended_days =
                            disruption_duration + supplier_lead + item.safety_stock_days;
                        let deficit_days =
                            (recommended_days as i32 - current_days as i32).max(0);
                        let deficit_units = deficit_days * item.daily_consumption as i32;
                        let cost_to_fill = deficit_units as f64 * item.unit_cost_eur;
                        let urgency = if deficit_days > 30 {
                            "critical"
                        } else if deficit_days > 14 {
                            "high"
                        } else if deficit_days > 0 {
                            "medium"
                        } else {
                            "low"
                        };
                        recs.push(BufferRecommendation {
                            component_id: item.component_id.clone(),
                            component_name: item.component_name.clone(),
                            current_days,
                            recommended_days,
                            deficit_days,
                            deficit_units,
                            cost_to_fill_eur: cost_to_fill,
                            urgency: urgency.to_string(),
                        });
                    }
                }
            }
            self.send(UiEvent::BufferRecommendationsReady(recs));
        }

        // ── Supplier Reallocation Analysis ──
        {
            // Known market alternatives for each component (mock data for demo)
            // (alt_name, alt_type, lead_delta_days, cost_premium_pct, feasibility, recommendation)
            type AltData = (&'static str, &'static str, i32, f64, &'static str, &'static str);
            let alt_map: HashMap<&str, AltData> = [
                ("MCU-3200",    ("NXP Semiconductors (Netherlands)",          "Emergency Qualification", 90, 45.0, "60-90 days",  "Begin AEC-Q100 qualification immediately")),
                ("ASIC-700",    ("Renesas Electronics (Japan, Pacific route)", "Emergency Qualification", 75, 38.0, "60-90 days",  "Issue parallel RFQ to Renesas and Infineon")),
                ("PWR-IC-500",  ("Texas Instruments (USA, air freight)",       "Spot Market",             14, 22.0, "Immediate",   "Place spot order – drop-in replacement confirmed")),
                ("MOSFET-200N", ("ON Semiconductor (Czech Republic)",          "Internal Qualification",  21, 15.0, "2-4 weeks",   "Fast-track EU qualification via local tech hub")),
                ("PCB-ASM-100", ("Würth Elektronik (Germany)",                 "Internal Qualification",   5, 20.0, "2-4 weeks",   "Contact EU PCB house for emergency capacity")),
                ("PCB-ASM-200", ("Würth Elektronik (Germany)",                 "Internal Qualification",   5, 20.0, "2-4 weeks",   "Contact EU PCB house for emergency capacity")),
                ("MEMS-ACC-50", ("STMicroelectronics (Italy)",                 "Emergency Qualification", 60, 25.0, "60-90 days",  "Compatible MEMS – begin qualification process")),
                ("MEMS-GYRO-30",("STMicroelectronics (Italy)",                 "Emergency Qualification", 60, 25.0, "60-90 days",  "Compatible gyroscope – parallel qualification track")),
            ].iter().copied().collect();

            let inv_name_map: HashMap<&str, &str> = inventory
                .iter()
                .map(|i| (i.component_id.as_str(), i.component_name.as_str()))
                .collect();

            let mut reallocation_options: Vec<SupplierReallocationOption> = Vec::new();
            for affected in &risk_assessment.affected_suppliers {
                for comp_id in &affected.components_at_risk {
                    let comp_name = inv_name_map.get(comp_id.as_str()).copied().unwrap_or(comp_id.as_str());
                    let opt = alt_map.get(comp_id.as_str());
                    reallocation_options.push(SupplierReallocationOption {
                        component_id: comp_id.clone(),
                        component_name: comp_name.to_string(),
                        affected_supplier: affected.supplier_name.clone(),
                        is_sole_source: affected.is_sole_source,
                        alternative_name: opt.map(|a| a.0.to_string()).unwrap_or_else(|| "Market research required".into()),
                        alternative_type: opt.map(|a| a.1.to_string()).unwrap_or_else(|| "Emergency Qualification".into()),
                        lead_time_delta_days: opt.map(|a| a.2).unwrap_or(90),
                        cost_premium_pct: opt.map(|a| a.3).unwrap_or(30.0),
                        feasibility: opt.map(|a| a.4.to_string()).unwrap_or_else(|| "60-90 days".into()),
                        recommendation: opt.map(|a| a.5.to_string()).unwrap_or_else(|| "Initiate supplier qualification process".into()),
                    });
                }
            }
            self.send(UiEvent::SupplierReallocationReady(reallocation_options));
        }

        // ── Layer 3: Mitigation Planning ──
        self.send(UiEvent::AgentStatusChanged(
            "Planning mitigation scenarios...".into(),
        ));
        step_counter += 1;

        let mitigation_plan = match planning::generate_mitigation_plan(
            &self.gemini,
            &disruption,
            &risk_assessment,
            &company,
            step_counter,
        )
        .await
        {
            Ok((plan, step)) => {
                self.send(UiEvent::ReasoningStepAdded(step.clone()));
                self.send(UiEvent::MitigationPlanReady(plan.clone()));
                {
                    let mut state = self.state.write().unwrap_or_else(|e| e.into_inner());
                    state.reasoning_trace.push(step);
                    state.mitigation_plans.push(plan.clone());
                }
                plan
            }
            Err(e) => {
                self.send(UiEvent::AgentError(format!("Planning failed: {e}")));
                return;
            }
        };

        // ── Layer 4: Action Generation ──
        self.send(UiEvent::AgentStatusChanged(
            "Generating actions...".into(),
        ));
        step_counter += 1;

        let actions = match action::generate_actions(
            &self.gemini,
            &disruption,
            &risk_assessment,
            &mitigation_plan,
            step_counter,
        )
        .await
        {
            Ok((mut actions, step)) => {
                self.send(UiEvent::ReasoningStepAdded(step.clone()));

                // Apply HITL thresholds before sending to UI
                let thresholds = {
                    let state = self.state.read().unwrap_or_else(|e| e.into_inner());
                    state.hitl_thresholds.clone()
                };
                Self::apply_hitl_thresholds(
                    &mut actions,
                    risk_assessment.overall_risk_score,
                    &thresholds,
                );

                for action in &actions {
                    self.send(UiEvent::ActionProposed(action.clone()));
                }
                {
                    let mut state = self.state.write().unwrap_or_else(|e| e.into_inner());
                    state.reasoning_trace.push(step);
                    state.actions.extend(actions.clone());
                }
                actions
            }
            Err(e) => {
                self.send(UiEvent::AgentError(format!("Action generation failed: {e}")));
                return;
            }
        };

        // ── Responsible AI / Bias Validation ──
        {
            let total_suppliers = suppliers.len() as u32;
            let sole_source_count = suppliers.iter().filter(|s| s.is_sole_source).count() as u32;

            // % of affected suppliers in Asia-Pacific high-risk region
            let high_risk_countries = ["China", "Taiwan", "South Korea", "Japan"];
            let affected_count = risk_assessment.affected_suppliers.len() as f64;
            let asia_pac_affected = risk_assessment.affected_suppliers.iter()
                .filter(|s| {
                    suppliers.iter().find(|sup| sup.id == s.supplier_id)
                        .map(|sup| high_risk_countries.contains(&sup.country.as_str()))
                        .unwrap_or(false)
                })
                .count() as f64;
            let geo_concentration_pct = if affected_count > 0.0 {
                asia_pac_affected / affected_count * 100.0
            } else { 0.0 };

            let avg_confidence = {
                let state = self.state.read().unwrap_or_else(|e| e.into_inner());
                if state.reasoning_trace.is_empty() { 0.0 }
                else {
                    state.reasoning_trace.iter().map(|s| s.confidence).sum::<f64>()
                        / state.reasoning_trace.len() as f64
                }
            };

            let thresholds = self.state.read().unwrap_or_else(|e| e.into_inner())
                .hitl_thresholds.clone();

            let sole_source_pct = sole_source_count as f64 / total_suppliers.max(1) as f64 * 100.0;

            let checks = vec![
                BiasCheck {
                    name: "Sole-Source Concentration".into(),
                    passed: sole_source_pct < 50.0,
                    detail: format!("{}/{} suppliers are sole-source ({:.0}% of network)",
                        sole_source_count, total_suppliers, sole_source_pct),
                },
                BiasCheck {
                    name: "Geographic Diversification".into(),
                    passed: geo_concentration_pct < 75.0,
                    detail: format!("{:.0}% of affected suppliers in Asia-Pacific region",
                        geo_concentration_pct),
                },
                BiasCheck {
                    name: "AI Confidence Calibration".into(),
                    passed: avg_confidence >= 0.70,
                    detail: format!("Average LLM reasoning confidence: {:.0}%",
                        avg_confidence * 100.0),
                },
                BiasCheck {
                    name: "Human Oversight Active".into(),
                    passed: true,
                    detail: format!("HITL thresholds configured: auto-approve <{}, escalate >{}",
                        thresholds.auto_approve_below, thresholds.escalate_above),
                },
                BiasCheck {
                    name: "Data Completeness".into(),
                    passed: !risk_assessment.affected_suppliers.is_empty(),
                    detail: format!("{} supplier records, {} inventory items analysed",
                        risk_assessment.affected_suppliers.len(), inventory.len()),
                },
            ];

            self.send(UiEvent::BiasValidationReady(BiasValidation {
                geo_concentration_pct,
                sole_source_count,
                total_suppliers,
                avg_confidence,
                checks,
            }));
        }

        // ── Layer 5: Memory ──
        self.send(UiEvent::AgentStatusChanged("Updating memory...".into()));

        let memory_entry = memory::create_memory_entry(
            &disruption,
            &risk_assessment,
            &mitigation_plan,
            &actions,
        );
        self.send(UiEvent::MemoryUpdated(memory_entry.clone()));

        // Assemble the analysis run before moving disruption into state
        let run = AnalysisRun {
            id: new_run_id(),
            timestamp: Utc::now(),
            disruption: disruption.clone(),
            risk: risk_assessment.clone(),
            plan: mitigation_plan.clone(),
            actions: actions.clone(),
            memory: memory_entry.clone(),
        };

        {
            let mut state = self.state.write().unwrap_or_else(|e| e.into_inner());
            state.memory.push(memory_entry);
            state.disruptions.push(disruption);
        }

        // ── Done ──
        self.send(UiEvent::AgentStatusChanged("Analysis complete".into()));
        self.send(UiEvent::AgentComplete);
        self.send(UiEvent::RunSaved(run));
    }
}
