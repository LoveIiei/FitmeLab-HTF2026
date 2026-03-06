use serde::Deserialize;

use crate::gemini::GeminiClient;
use crate::models::*;

use super::perception::PerceptionOutput;

#[derive(Deserialize)]
struct LlmRiskResult {
    overall_risk_score: u32,
    reasoning: String,
    confidence: f64,
}

pub async fn assess_risk(
    gemini: &GeminiClient,
    disruption: &Disruption,
    perception: &PerceptionOutput,
    suppliers: &[Supplier],
    inventory: &[InventoryItem],
    company: &Company,
    step_number: u32,
) -> Result<(RiskAssessment, ReasoningStep), String> {
    let start = std::time::Instant::now();

    // Deterministic pre-calculation
    let mut affected_suppliers_detail = Vec::new();
    let mut min_days_of_stock = u32::MAX;
    let mut total_daily_revenue_at_risk = 0.0;

    for sup_id in &perception.affected_supplier_ids {
        let supplier = suppliers.iter().find(|s| &s.id == sup_id);
        let supplier = match supplier {
            Some(s) => s,
            None => continue,
        };

        let mut components_at_risk = Vec::new();
        let mut supplier_min_stock = u32::MAX;

        for comp in &supplier.components {
            if let Some(inv) = inventory.iter().find(|i| i.component_id == *comp) {
                let dos = inv.days_of_stock();
                components_at_risk.push(comp.clone());
                supplier_min_stock = supplier_min_stock.min(dos);
                total_daily_revenue_at_risk +=
                    inv.daily_consumption as f64 * inv.unit_cost_eur;
            }
        }

        min_days_of_stock = min_days_of_stock.min(supplier_min_stock);

        let impact = if supplier.is_sole_source && supplier_min_stock < 45 {
            "Critical"
        } else if supplier_min_stock < 30 {
            "High"
        } else {
            "Medium"
        };

        affected_suppliers_detail.push(AffectedSupplier {
            supplier_id: supplier.id.clone(),
            supplier_name: supplier.name.clone(),
            components_at_risk,
            days_of_stock_remaining: supplier_min_stock,
            is_sole_source: supplier.is_sole_source,
            impact_level: impact.into(),
            reliability_score: supplier.reliability_score,
        });
    }

    let production_days_at_risk = if min_days_of_stock == u32::MAX {
        0
    } else {
        perception
            .estimated_duration_days
            .saturating_sub(min_days_of_stock)
    };

    let revenue_at_risk = total_daily_revenue_at_risk * production_days_at_risk as f64;

    // LLM reasoning on top of deterministic data
    let system_prompt = "You are a supply chain risk analyst. Given pre-calculated data, provide an overall risk score and reasoning. Respond in JSON only.";

    let supplier_summary: Vec<String> = affected_suppliers_detail
        .iter()
        .map(|s| {
            format!(
                "- {} ({}): {} days stock, sole source: {}, impact: {}, components: {:?}",
                s.supplier_name,
                s.supplier_id,
                s.days_of_stock_remaining,
                s.is_sole_source,
                s.impact_level,
                s.components_at_risk,
            )
        })
        .collect();

    let user_prompt = format!(
        r#"Assess overall risk for this disruption:

COMPANY: {} ({}, {}, EUR {} revenue, {:?} risk appetite)

DISRUPTION: {}
Classification: {}
Estimated duration: {} days

AFFECTED SUPPLIERS:
{}

PRE-CALCULATED METRICS:
- Minimum days of stock across affected components: {}
- Production days at risk: {}
- Daily revenue at risk: EUR {:.0}
- Total revenue at risk: EUR {:.0}

Respond with this JSON:
{{
  "overall_risk_score": <0-100>,
  "reasoning": "3-4 sentences explaining the risk assessment",
  "confidence": <0.0-1.0>
}}"#,
        company.name,
        company.country,
        company.industry,
        company.revenue_eur,
        company.risk_appetite,
        disruption.title,
        perception.classification,
        perception.estimated_duration_days,
        supplier_summary.join("\n"),
        min_days_of_stock,
        production_days_at_risk,
        total_daily_revenue_at_risk,
        revenue_at_risk,
    );

    let llm_result: LlmRiskResult = gemini.generate_typed(system_prompt, &user_prompt).await?;
    let duration = start.elapsed().as_millis() as u64;

    let assessment = RiskAssessment {
        disruption_id: disruption.id.clone(),
        disruption_probability: 0.95, // Red Sea closure is confirmed, not probabilistic
        affected_suppliers: affected_suppliers_detail,
        production_days_at_risk,
        revenue_at_risk_eur: revenue_at_risk,
        overall_risk_score: llm_result.overall_risk_score,
        reasoning: llm_result.reasoning.clone(),
    };

    let reasoning_step = ReasoningStep {
        step_number,
        layer: "Risk Assessment".into(),
        input_summary: format!(
            "{} affected suppliers, {} days min stock",
            assessment.affected_suppliers.len(),
            min_days_of_stock
        ),
        output_summary: format!(
            "Risk score: {}/100. {} production days at risk. EUR {:.0} revenue at risk.",
            assessment.overall_risk_score, production_days_at_risk, revenue_at_risk
        ),
        llm_prompt: user_prompt,
        llm_response: llm_result.reasoning,
        confidence: llm_result.confidence,
        duration_ms: duration,
    };

    Ok((assessment, reasoning_step))
}
