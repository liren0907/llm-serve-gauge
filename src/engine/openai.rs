use super::{BenchmarkEngine, EngineResponse};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct ModelListResponse {
    data: Option<Vec<ModelInfo>>,
}

#[derive(Deserialize)]
struct ModelInfo {
    id: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    usage: Option<UsageInfo>,
}

#[derive(Deserialize)]
struct UsageInfo {
    completion_tokens: Option<u64>,
}

pub struct OpenAIEngine {
    base_url: String,
    model_id: String,
    client: Client,
}

impl OpenAIEngine {
    pub fn new(base_url: String, model_id: Option<String>) -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()?;

        Ok(Self {
            base_url,
            model_id: model_id.unwrap_or_default(),
            client,
        })
    }

    pub fn model_id_is_empty(&self) -> bool {
        self.model_id.is_empty()
    }

    /// Auto-detect model by calling /v1/models and picking the first one.
    pub async fn list_models_and_set_first(&mut self) -> Option<String> {
        let url = join_base_url(&self.base_url, "/v1/models");
        let resp = match self.client.get(&url).send().await {
            Ok(r) => r,
            Err(err) => {
                println!("Failed to list models: {}", err);
                return None;
            }
        };

        if !resp.status().is_success() {
            println!("Failed to list models: HTTP {}", resp.status());
            return None;
        }

        let data: ModelListResponse = match resp.json().await {
            Ok(data) => data,
            Err(err) => {
                println!("Failed to parse model list: {}", err);
                return None;
            }
        };

        let first_id = data
            .data
            .and_then(|items| items.into_iter().next())
            .map(|item| item.id);

        if let Some(id) = first_id {
            self.model_id = id.clone();
            return Some(id);
        }

        None
    }
}

impl BenchmarkEngine for OpenAIEngine {
    async fn send_request(
        &self,
        prompt: &str,
    ) -> Result<EngineResponse, Box<dyn std::error::Error + Send + Sync>> {
        let url = join_base_url(&self.base_url, "/v1/chat/completions");

        let payload = json!({
            "model": self.model_id,
            "messages": [{"role": "user", "content": prompt}],
            "max_tokens": 1024,
            "stream": false
        });

        let resp = self.client.post(&url).json(&payload).send().await?;

        if !resp.status().is_success() {
            return Err(format!("HTTP {}", resp.status()).into());
        }

        let data: ChatResponse = resp.json().await?;

        let tokens = data.usage.and_then(|u| u.completion_tokens).unwrap_or(0);

        Ok(EngineResponse {
            tokens,
            engine_duration_ns: None,
        })
    }

    fn name(&self) -> &str {
        "openai"
    }

    fn model_name(&self) -> &str {
        &self.model_id
    }
}

fn join_base_url(base_url: &str, path: &str) -> String {
    let mut base = base_url.trim_end_matches('/').to_string();
    if base.ends_with("/v1") && path.starts_with("/v1/") {
        base = base.trim_end_matches("/v1").to_string();
    }
    format!("{}{}", base, path)
}
