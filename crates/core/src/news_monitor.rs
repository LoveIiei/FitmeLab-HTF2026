use std::collections::HashSet;

use chrono::Utc;
use serde::Deserialize;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::agent::UiEvent;
use crate::gemini::GeminiClient;
use crate::models::{Disruption, DisruptionType, Severity};

const GDELT_URL: &str =
    "https://api.gdeltproject.org/api/v2/doc/doc\
     ?query=shipping+supply+chain+disruption\
     &mode=artlist&maxrecords=10&format=json&timespan=2h";

const POLL_INTERVAL_SECS: u64 = 300; // 5 minutes
const CONFIDENCE_THRESHOLD: f64 = 0.70;

#[derive(Deserialize)]
struct GdeltResponse {
    #[serde(default)]
    articles: Vec<GdeltArticle>,
}

#[derive(Deserialize)]
struct GdeltArticle {
    title: String,
    url: String,
}

#[derive(Deserialize)]
struct ClassificationResult {
    is_supply_chain_disruption: bool,
    confidence: f64,
    disruption_type: String,
    affected_regions: Vec<String>,
    severity: String,
    summary: String,
}

pub struct NewsMonitor {
    client: reqwest::Client,
    gemini: GeminiClient,
    ui_tx: mpsc::UnboundedSender<UiEvent>,
    seen_urls: HashSet<String>,
}

impl NewsMonitor {
    pub fn new(api_key: String, ui_tx: mpsc::UnboundedSender<UiEvent>) -> Self {
        Self {
            client: reqwest::Client::new(),
            gemini: GeminiClient::new(api_key),
            ui_tx,
            seen_urls: HashSet::new(),
        }
    }

    pub async fn start(mut self) {
        let _ = self
            .ui_tx
            .send(UiEvent::NewsMonitorStatus("📡 Monitoring".into()));

        loop {
            self.poll_once().await;
            tokio::time::sleep(std::time::Duration::from_secs(POLL_INTERVAL_SECS)).await;
        }
    }

    async fn poll_once(&mut self) {
        let _ = self
            .ui_tx
            .send(UiEvent::NewsMonitorStatus("📡 Checking...".into()));

        let response = match self.client.get(GDELT_URL).send().await {
            Ok(r) => r,
            Err(e) => {
                let _ = self
                    .ui_tx
                    .send(UiEvent::NewsMonitorStatus(format!("📡 Fetch error: {e}")));
                return;
            }
        };

        let gdelt: GdeltResponse = match response.json().await {
            Ok(g) => g,
            Err(_) => {
                let _ = self
                    .ui_tx
                    .send(UiEvent::NewsMonitorStatus("📡 Parse error".into()));
                return;
            }
        };

        for article in &gdelt.articles {
            if self.seen_urls.contains(&article.url) {
                continue;
            }
            self.seen_urls.insert(article.url.clone());

            if let Some(disruption) = self.classify(&article.title).await {
                let _ = self.ui_tx.send(UiEvent::NewsDisruptionDetected(
                    disruption,
                    article.title.clone(),
                ));
            }
        }

        let now = Utc::now();
        let _ = self.ui_tx.send(UiEvent::NewsMonitorStatus(format!(
            "📡 Monitoring • {}",
            now.format("%H:%M UTC")
        )));
    }

    async fn classify(&self, title: &str) -> Option<Disruption> {
        let system = "You are a supply chain risk analyst. \
            Classify if the given news headline represents a supply chain disruption. \
            Respond with valid JSON only, no markdown.";

        let user = format!(
            "Classify this news headline for supply chain impact:\n\
            \"{title}\"\n\n\
            Respond with JSON:\n\
            {{\n\
              \"is_supply_chain_disruption\": true or false,\n\
              \"confidence\": 0.0 to 1.0,\n\
              \"disruption_type\": \"geopolitical\" or \"natural_disaster\" or \"logistics\" or \"supplier_failure\",\n\
              \"affected_regions\": [\"region1\"],\n\
              \"severity\": \"low\" or \"medium\" or \"high\" or \"critical\",\n\
              \"summary\": \"one sentence summary\"\n\
            }}"
        );

        let result: ClassificationResult = self.gemini.generate_typed(&system, &user).await.ok()?;

        if !result.is_supply_chain_disruption || result.confidence < CONFIDENCE_THRESHOLD {
            return None;
        }

        let disruption_type = match result.disruption_type.as_str() {
            "natural_disaster" => DisruptionType::NaturalDisaster,
            "logistics" => DisruptionType::Logistics,
            "supplier_failure" => DisruptionType::SupplierFailure,
            _ => DisruptionType::Geopolitical,
        };

        let severity = match result.severity.as_str() {
            "low" => Severity::Low,
            "medium" => Severity::Medium,
            "critical" => Severity::Critical,
            _ => Severity::High,
        };

        Some(Disruption {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            disruption_type,
            affected_regions: result.affected_regions,
            severity,
            detected_at: Utc::now(),
            source: "GDELT News Monitor".into(),
            raw_signal: result.summary,
        })
    }
}
