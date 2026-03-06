use serde::Deserialize;
use uuid::Uuid;

use crate::gemini::GeminiClient;
use crate::models::*;

#[derive(Deserialize)]
struct LlmActionsResult {
    actions: Vec<LlmAction>,
    confidence: f64,
}

#[derive(Deserialize)]
struct LlmAction {
    action_type: String,
    priority: String,
    title: String,
    detail: String,
    target: String,
}

pub async fn generate_actions(
    gemini: &GeminiClient,
    disruption: &Disruption,
    risk: &RiskAssessment,
    plan: &MitigationPlan,
    step_number: u32,
) -> Result<(Vec<PlannedAction>, ReasoningStep), String> {
    let start = std::time::Instant::now();

    let recommended = plan
        .scenarios
        .iter()
        .find(|s| s.id == plan.recommended_scenario_id);

    let scenario_desc = recommended
        .map(|s| {
            format!(
                "Recommended scenario: '{}'\nActions: {:?}\nCost: EUR {:.0}\nDelay: {} days",
                s.name, s.actions, s.estimated_cost_eur, s.estimated_delay_days
            )
        })
        .unwrap_or_else(|| "No recommended scenario".into());

    let system_prompt = "You are a supply chain action planner. Generate specific, executable actions (emails, purchase orders, escalations). Respond in JSON only.";

    let user_prompt = format!(
        r#"Generate concrete actions for this mitigation plan:

DISRUPTION: {}
RISK SCORE: {}/100

AFFECTED SUPPLIERS:
{}

{}

Generate 4-6 specific actions. For emails, write the full email body. For POs, specify quantities and reasoning.

Action types: "email", "purchase_order", "route_change", "buffer_stock", "escalation"
Priority levels: "low", "medium", "high", "critical"

Respond with:
{{
  "actions": [
    {{
      "action_type": "email|purchase_order|route_change|buffer_stock|escalation",
      "priority": "low|medium|high|critical",
      "title": "short title",
      "detail": "full detail (email body, PO specifics, etc.)",
      "target": "recipient or system"
    }}
  ],
  "confidence": <0.0-1.0>
}}"#,
        disruption.title,
        risk.overall_risk_score,
        risk.affected_suppliers
            .iter()
            .map(|s| format!(
                "- {} ({}): {:?}, sole source={}, {} days stock",
                s.supplier_name,
                s.supplier_id,
                s.components_at_risk,
                s.is_sole_source,
                s.days_of_stock_remaining
            ))
            .collect::<Vec<_>>()
            .join("\n"),
        scenario_desc,
    );

    let result: LlmActionsResult = gemini.generate_typed(system_prompt, &user_prompt).await?;
    let duration = start.elapsed().as_millis() as u64;

    let actions: Vec<PlannedAction> = result
        .actions
        .into_iter()
        .map(|a| {
            let action_type = match a.action_type.to_lowercase().as_str() {
                "email" => ActionType::Email,
                "purchase_order" => ActionType::PurchaseOrder,
                "route_change" => ActionType::RouteChange,
                "buffer_stock" => ActionType::BufferStock,
                "escalation" => ActionType::Escalation,
                _ => ActionType::Email,
            };
            let priority = match a.priority.to_lowercase().as_str() {
                "low" => Priority::Low,
                "medium" => Priority::Medium,
                "high" => Priority::High,
                "critical" => Priority::Critical,
                _ => Priority::Medium,
            };
            PlannedAction {
                id: Uuid::new_v4().to_string(),
                action_type,
                priority,
                status: ActionStatus::Proposed,
                title: a.title,
                detail: a.detail,
                target: a.target,
            }
        })
        .collect();

    let reasoning_step = ReasoningStep {
        step_number,
        layer: "Action Generation".into(),
        input_summary: format!("Recommended scenario: {}", plan.recommended_scenario_id),
        output_summary: format!("Generated {} actions", actions.len()),
        llm_prompt: user_prompt,
        llm_response: format!("{} actions generated", actions.len()),
        confidence: result.confidence,
        duration_ms: duration,
    };

    Ok((actions, reasoning_step))
}
