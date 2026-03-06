use serde::Deserialize;

use crate::gemini::GeminiClient;
use crate::models::*;

#[derive(Debug, Deserialize)]
struct PerceptionResult {
    classification: String,
    affected_supplier_ids: Vec<String>,
    estimated_duration_days: u32,
    confidence: f64,
    summary: String,
}

pub struct PerceptionOutput {
    pub affected_supplier_ids: Vec<String>,
    pub classification: String,
    pub estimated_duration_days: u32,
    pub summary: String,
    pub reasoning_step: ReasoningStep,
}

pub async fn analyze_disruption(
    gemini: &GeminiClient,
    disruption: &Disruption,
    suppliers: &[Supplier],
    step_number: u32,
) -> Result<PerceptionOutput, String> {
    let start = std::time::Instant::now();

    // Pre-compute which suppliers have routes through affected regions
    let mut potentially_affected = Vec::new();
    for supplier in suppliers {
        for route in &supplier.shipping_routes {
            let hits: Vec<&String> = route
                .waypoints
                .iter()
                .filter(|wp| {
                    disruption
                        .affected_regions
                        .iter()
                        .any(|r| wp.to_lowercase().contains(&r.to_lowercase()))
                })
                .collect();
            if !hits.is_empty() {
                potentially_affected.push(format!(
                    "- {} ({}): route '{}' passes through {:?}. Sole source: {}. Components: {:?}",
                    supplier.name,
                    supplier.id,
                    route.description,
                    hits,
                    supplier.is_sole_source,
                    supplier.components,
                ));
            }
        }
    }

    let system_prompt = "You are a supply chain disruption analyst. Classify disruptions and identify affected suppliers. Respond in JSON only.";

    let user_prompt = format!(
        r#"Analyze this supply chain disruption:

DISRUPTION:
- Title: {}
- Type: {:?}
- Severity: {:?}
- Affected Regions: {:?}
- Signal: {}

POTENTIALLY AFFECTED SUPPLIERS (pre-screened by route analysis):
{}

Respond with this exact JSON structure:
{{
  "classification": "brief category (e.g. 'Maritime Route Disruption - Geopolitical')",
  "affected_supplier_ids": ["SUP-001", ...],
  "estimated_duration_days": <number>,
  "confidence": <0.0-1.0>,
  "summary": "2-3 sentence analysis"
}}"#,
        disruption.title,
        disruption.disruption_type,
        disruption.severity,
        disruption.affected_regions,
        disruption.raw_signal,
        potentially_affected.join("\n"),
    );

    let result: PerceptionResult = gemini.generate_typed(system_prompt, &user_prompt).await?;
    let duration = start.elapsed().as_millis() as u64;

    let reasoning_step = ReasoningStep {
        step_number,
        layer: "Perception".into(),
        input_summary: format!("Disruption: {}", disruption.title),
        output_summary: format!(
            "Classified as '{}'. {} suppliers affected. Est. duration: {} days.",
            result.classification,
            result.affected_supplier_ids.len(),
            result.estimated_duration_days
        ),
        llm_prompt: user_prompt.clone(),
        llm_response: result.summary.clone(),
        confidence: result.confidence,
        duration_ms: duration,
    };

    Ok(PerceptionOutput {
        affected_supplier_ids: result.affected_supplier_ids,
        classification: result.classification,
        estimated_duration_days: result.estimated_duration_days,
        summary: result.summary,
        reasoning_step,
    })
}
