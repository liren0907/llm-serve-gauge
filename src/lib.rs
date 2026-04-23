pub mod benchmark;
pub mod bridge;
pub mod cli;
pub mod engine;
pub mod prompts;
pub mod report;
pub mod stats;
pub mod types;

// Re-exports for convenient access
pub use benchmark::BenchmarkRunner;
pub use cli::{Cli, Mode, OllamaArgs, OpenaiArgs};
pub use engine::{BenchmarkEngine, OllamaEngine, OpenAIEngine};
pub use prompts::DEFAULT_PROMPTS;
pub use report::BenchmarkReporter;
pub use types::{BenchmarkMetrics, RequestResult};
