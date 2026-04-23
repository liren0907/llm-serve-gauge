use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "llm-serve-gauge",
    version,
    about = "Unified LLM benchmark tool"
)]
pub struct Cli {
    #[command(subcommand)]
    pub mode: Mode,
    /// Use Python implementation via uv
    #[arg(long, global = true)]
    pub use_python: bool,
}

#[derive(Subcommand)]
pub enum Mode {
    /// Run benchmark on Ollama
    Ollama(OllamaArgs),
    /// Run benchmark on OpenAI-compatible API (KServe, vLLM, TGI, etc.)
    Openai(OpenaiArgs),
}

#[derive(Parser)]
pub struct OllamaArgs {
    /// Ollama model name (e.g., gemma:2b)
    #[arg(long)]
    pub model: String,
    /// Ollama base URL (default: http://localhost:11434)
    #[arg(long)]
    pub url: Option<String>,
    /// Optional custom prompt to repeat
    #[arg(long)]
    pub prompt: Option<String>,
    /// Total number of requests to send
    #[arg(long, default_value_t = 10)]
    pub requests: usize,
    /// Concurrency level
    #[arg(long, default_value_t = 1)]
    pub concurrency: usize,
    /// Enable concurrency sweep mode
    #[arg(long, default_value_t = false)]
    pub sweep: bool,
    /// Comma-separated concurrency levels (used with --sweep)
    #[arg(long, default_value = "1,2,4,8,16")]
    pub concurrency_levels: String,
    /// Generate plot (used with --sweep)
    #[arg(long, default_value_t = false)]
    pub plot: bool,
}

#[derive(Parser)]
pub struct OpenaiArgs {
    /// Base URL (e.g., http://localhost:8080)
    #[arg(long)]
    pub url: String,
    /// Model ID (optional, will auto-detect if empty)
    #[arg(long)]
    pub model: Option<String>,
    /// Optional custom prompt to repeat
    #[arg(long)]
    pub prompt: Option<String>,
    /// Total number of requests to send
    #[arg(long, default_value_t = 10)]
    pub requests: usize,
    /// Concurrency level
    #[arg(long, default_value_t = 1)]
    pub concurrency: usize,
    /// Enable concurrency sweep mode
    #[arg(long, default_value_t = false)]
    pub sweep: bool,
    /// Comma-separated concurrency levels (used with --sweep)
    #[arg(long, default_value = "1,2,4,8,16")]
    pub concurrency_levels: String,
    /// Generate plot (used with --sweep)
    #[arg(long, default_value_t = false)]
    pub plot: bool,
}

/// Parse comma-separated concurrency levels string into a vector
pub fn parse_levels(levels: &str) -> Vec<usize> {
    levels
        .split(',')
        .filter_map(|part| part.trim().parse::<usize>().ok())
        .filter(|value| *value > 0)
        .collect()
}
