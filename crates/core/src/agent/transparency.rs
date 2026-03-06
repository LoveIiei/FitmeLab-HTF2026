use crate::models::ReasoningStep;

/// Builds a summary of the full reasoning trace for display
pub fn build_trace_summary(steps: &[ReasoningStep]) -> String {
    let mut summary = String::new();
    summary.push_str("=== Agent Reasoning Trace ===\n\n");

    for step in steps {
        summary.push_str(&format!(
            "Step {}: {} (confidence: {:.0}%, {}ms)\n",
            step.step_number,
            step.layer,
            step.confidence * 100.0,
            step.duration_ms,
        ));
        summary.push_str(&format!("  Input:  {}\n", step.input_summary));
        summary.push_str(&format!("  Output: {}\n\n", step.output_summary));
    }

    let total_ms: u64 = steps.iter().map(|s| s.duration_ms).sum();
    summary.push_str(&format!(
        "Total: {} steps, {}ms\n",
        steps.len(),
        total_ms
    ));

    summary
}
