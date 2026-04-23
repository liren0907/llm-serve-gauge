use super::{BenchmarkEngine, EngineResponse};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct OllamaChatResponse {
    #[serde(default)]
    eval_count: u64,
    #[serde(default)]
    eval_duration: u64,
}

pub struct OllamaEngine {
    model_name: String,
    base_url: String,
    client: Client,
}

impl OllamaEngine {
    pub fn new(model_name: String, base_url: Option<String>) -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()?;

        Ok(Self {
            model_name,
            base_url: base_url.unwrap_or_else(|| "http://localhost:11434".to_string()),
            client,
        })
    }
}

impl BenchmarkEngine for OllamaEngine {
    async fn send_request(
        &self,
        prompt: &str,
    ) -> Result<EngineResponse, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/api/chat", self.base_url.trim_end_matches('/'));

        let payload = json!({
            "model": self.model_name,
            "messages": [{"role": "user", "content": prompt}],
            "options": {"num_predict": -1},
            "stream": false
        });

        let resp = self.client.post(&url).json(&payload).send().await?;

        if !resp.status().is_success() {
            return Err(format!("HTTP {}", resp.status()).into());
        }

        let data: OllamaChatResponse = resp.json().await?;

        if data.eval_count == 0 {
            return Err("received 0 tokens in response".into());
        }

        Ok(EngineResponse {
            tokens: data.eval_count,
            engine_duration_ns: Some(data.eval_duration),
        })
    }

    fn name(&self) -> &str {
        "ollama"
    }

    fn model_name(&self) -> &str {
        &self.model_name
    }
}
