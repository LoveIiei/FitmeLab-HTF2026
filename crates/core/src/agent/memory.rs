use chrono::Utc;
use uuid::Uuid;

use crate::models::*;

pub fn create_memory_entry(
    disruption: &Disruption,
    risk: &RiskAssessment,
    plan: &MitigationPlan,
    actions: &[PlannedAction],
) -> MemoryEntry {
    let recommended = plan
        .scenarios
        .iter()
        .find(|s| s.id == plan.recommended_scenario_id);

    let mitigation_chosen = recommended
        .map(|s| format!("{}: {}", s.name, s.description))
        .unwrap_or_else(|| "None selected".into());

    let lessons = vec![
        format!(
            "Disruption '{}' had risk score {}/100",
            disruption.title, risk.overall_risk_score
        ),
        format!(
            "{} suppliers were affected, {} actions generated",
            risk.affected_suppliers.len(),
            actions.len()
        ),
        format!(
            "Sole-source dependencies identified: {}",
            risk.affected_suppliers
                .iter()
                .filter(|s| s.is_sole_source)
                .map(|s| s.supplier_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];

    MemoryEntry {
        id: Uuid::new_v4().to_string(),
        timestamp: Utc::now(),
        disruption_summary: format!(
            "{} (Risk: {}/100, {} days at risk, EUR {:.0} revenue at risk)",
            disruption.title,
            risk.overall_risk_score,
            risk.production_days_at_risk,
            risk.revenue_at_risk_eur
        ),
        mitigation_chosen,
        outcome: "Pending - actions proposed, awaiting approval".into(),
        lessons_learned: lessons,
    }
}
