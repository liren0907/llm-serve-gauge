mod ollama;
mod openai;

pub use ollama::OllamaEngine;
pub use openai::OpenAIEngine;

/// Response from a single engine request.
pub struct EngineResponse {
    /// Number of tokens generated.
    pub tokens: u64,
    /// Engine-reported generation duration in nanoseconds (Ollama only).
    pub engine_duration_ns: Option<u64>,
}

/// Abstraction over different LLM serving backends.
///
/// Each engine only needs to know how to send one request and parse the response.
/// All benchmarking logic (concurrency, metrics, sweep) lives in `BenchmarkRunner`.
pub trait BenchmarkEngine: Send + Sync {
    fn send_request(
        &self,
        prompt: &str,
    ) -> impl std::future::Future<
        Output = Result<EngineResponse, Box<dyn std::error::Error + Send + Sync>>,
    > + Send;

    fn name(&self) -> &str;
    fn model_name(&self) -> &str;
}
