use serde::Deserialize;

use crate::gemini::GeminiClient;
use crate::models::*;

#[derive(Deserialize)]
struct LlmPlanningResult {
    scenarios: Vec<LlmScenario>,
    recommended_scenario_index: usize,
    reasoning: String,
    confidence: f64,
}

#[derive(Deserialize)]
struct LlmScenario {
    name: String,
    description: String,
    actions: Vec<String>,
    estimated_cost_eur: f64,
    estimated_delay_days: u32,
    service_level_impact: String,
}

pub async fn generate_mitigation_plan(
    gemini: &GeminiClient,
    disruption: &Disruption,
    risk: &RiskAssessment,
    company: &Company,
    step_number: u32,
) -> Result<(MitigationPlan, ReasoningStep), String> {
    let start = std::time::Instant::now();

    let supplier_impact: Vec<String> = risk
        .affected_suppliers
        .iter()
        .map(|s| {
            format!(
                "- {}: {} days stock, sole source={}, impact={}, components={:?}",
                s.supplier_name,
                s.days_of_stock_remaining,
                s.is_sole_source,
                s.impact_level,
                s.components_at_risk,
            )
        })
        .collect();

    let system_prompt = "You are a supply chain mitigation strategist. Generate 3 actionable mitigation scenarios with trade-offs. Respond in JSON only.";

    let user_prompt = format!(
        r#"Generate mitigation scenarios for this disruption:

COMPANY: {} (EUR {} revenue, {:?} risk appetite)
DISRUPTION: {}
RISK SCORE: {}/100
PRODUCTION DAYS AT RISK: {}
REVENUE AT RISK: EUR {:.0}

AFFECTED SUPPLIERS:
{}

Generate exactly 3 scenarios ranging from conservative to aggressive. Each should have concrete actions.

Respond with this JSON:
{{
  "scenarios": [
    {{
      "name": "short name",
      "description": "1-2 sentence description",
      "actions": ["action 1", "action 2", ...],
      "estimated_cost_eur": <number>,
      "estimated_delay_days": <number>,
      "service_level_impact": "None/Minor/Moderate/Significant"
    }}
  ],
  "recommended_scenario_index": <0-2>,
  "reasoning": "why you recommend this scenario",
  "confidence": <0.0-1.0>
}}"#,
        company.name,
        company.revenue_eur,
        company.risk_appetite,
        disruption.title,
        risk.overall_risk_score,
        risk.production_days_at_risk,
        risk.revenue_at_risk_eur,
        supplier_impact.join("\n"),
    );

    let result: LlmPlanningResult = gemini.generate_typed(system_prompt, &user_prompt).await?;
    let duration = start.elapsed().as_millis() as u64;

    let scenarios: Vec<MitigationScenario> = result
        .scenarios
        .into_iter()
        .enumerate()
        .map(|(i, s)| MitigationScenario {
            id: format!("SCEN-{:03}", i + 1),
            name: s.name,
            description: s.description,
            actions: s.actions,
            estimated_cost_eur: s.estimated_cost_eur,
            estimated_delay_days: s.estimated_delay_days,
            service_level_impact: s.service_level_impact,
        })
        .collect();

    let recommended_id = scenarios
        .get(result.recommended_scenario_index)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| "SCEN-001".into());

    let plan = MitigationPlan {
        disruption_id: disruption.id.clone(),
        scenarios,
        recommended_scenario_id: recommended_id,
        reasoning: result.reasoning.clone(),
    };

    let reasoning_step = ReasoningStep {
        step_number,
        layer: "Mitigation Planning".into(),
        input_summary: format!("Risk score {}/100, {} suppliers affected", risk.overall_risk_score, risk.affected_suppliers.len()),
        output_summary: format!(
            "Generated {} scenarios. Recommended: {}",
            plan.scenarios.len(),
            plan.recommended_scenario_id
        ),
        llm_prompt: user_prompt,
        llm_response: result.reasoning,
        confidence: result.confidence,
        duration_ms: duration,
    };

    Ok((plan, reasoning_step))
}
