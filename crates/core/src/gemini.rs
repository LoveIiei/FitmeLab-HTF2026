use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct GeminiClient {
    client: Client,
    api_key: String,
    model: String,
}

// ── Gemini API request/response types ──

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_instruction: Option<Content>,
    generation_config: GenerationConfig,
}

#[derive(Serialize, Deserialize)]
struct Content {
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    #[serde(default)]
    text: String,
    /// gemini-2.5-flash thinking mode: skip thought parts when assembling the response.
    /// Only present in API responses, never sent in requests.
    #[serde(default, skip_serializing)]
    thought: bool,
}

#[derive(Serialize)]
struct GenerationConfig {
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_mime_type: Option<String>,
    max_output_tokens: u32,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<Candidate>>,
    #[serde(default)]
    error: Option<GeminiError>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Content,
}

#[derive(Deserialize, Debug)]
struct GeminiError {
    message: String,
}

impl GeminiClient {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            model: "gemini-2.5-flash".into(),
        }
    }

    pub async fn generate(&self, system_prompt: &str, user_prompt: &str) -> Result<String, String> {
        self.call_api(system_prompt, user_prompt, None).await
    }

    pub async fn generate_typed<T: DeserializeOwned>(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<T, String> {
        let raw = self
            .call_api(system_prompt, user_prompt, Some("application/json"))
            .await?;

        // Fast path: direct parse
        if let Ok(result) = serde_json::from_str::<T>(&raw) {
            return Ok(result);
        }

        // Fallback: extract JSON from potential markdown code fences or leading noise
        let extracted = Self::extract_json(&raw);
        serde_json::from_str::<T>(extracted)
            .map_err(|e| format!("JSON parse failed: {e}"))
    }

    /// Extract the first JSON object/array from a string, stripping markdown fences or preamble.
    fn extract_json(text: &str) -> &str {
        // Strip ```json ... ``` fences
        if let Some(fence_start) = text.find("```json") {
            let after = &text[fence_start + 7..];
            if let Some(fence_end) = after.find("```") {
                return after[..fence_end].trim();
            }
        }
        // Strip ``` ... ``` fences (no language tag)
        if let Some(fence_start) = text.find("```") {
            let after = &text[fence_start + 3..];
            if let Some(fence_end) = after.find("```") {
                return after[..fence_end].trim();
            }
        }
        // Find first { or [ and return from there
        if let Some(pos) = text.find('{').or_else(|| text.find('[')) {
            return &text[pos..];
        }
        text
    }

    async fn call_api(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        response_mime_type: Option<&str>,
    ) -> Result<String, String> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let request = GeminiRequest {
            system_instruction: Some(Content {
                role: None,
                parts: vec![Part {
                    text: system_prompt.to_string(),
                    thought: false,
                }],
            }),
            contents: vec![Content {
                role: Some("user".into()),
                parts: vec![Part {
                    text: user_prompt.to_string(),
                    thought: false,
                }],
            }],
            generation_config: GenerationConfig {
                temperature: 0.3,
                response_mime_type: response_mime_type.map(String::from),
                max_output_tokens: 16384,
            },
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                // Sanitize: avoid leaking API key from URL in error messages
                let msg = e.to_string();
                if msg.contains("key=") {
                    "HTTP request to Gemini API failed (connection error)".to_string()
                } else {
                    format!("HTTP request failed: {msg}")
                }
            })?;

        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|e| format!("Failed to read response body: {e}"))?;

        if !status.is_success() {
            // Sanitize: truncate body to avoid leaking API keys in error messages
            let safe_body: String = body.chars().take(200).collect();
            return Err(format!("Gemini API error ({}): {}", status, safe_body));
        }

        let gemini_resp: GeminiResponse =
            serde_json::from_str(&body).map_err(|e| format!("Failed to parse response: {e}"))?;

        if let Some(err) = gemini_resp.error {
            return Err(format!("Gemini error: {}", err.message));
        }

        let text = gemini_resp
            .candidates
            .and_then(|c| c.into_iter().next())
            .map(|c| {
                c.content
                    .parts
                    .into_iter()
                    .filter(|p| !p.thought) // skip thinking-mode internal reasoning parts
                    .map(|p| p.text)
                    .collect::<Vec<_>>()
                    .join("")
            })
            .ok_or_else(|| "No candidates in Gemini response".to_string())?;

        Ok(text)
    }
}
