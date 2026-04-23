use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BenchmarkMetrics {
    #[serde(rename = "Concurrency")]
    pub concurrency: usize,
    #[serde(rename = "Total_Requests")]
    pub total_requests: usize,
    #[serde(rename = "Successful")]
    pub successful_requests: usize,
    #[serde(rename = "Failed")]
    pub failed_requests: usize,
    #[serde(rename = "Total_Tokens")]
    pub total_tokens: u64,
    #[serde(rename = "Wall_Time")]
    pub total_wall_time: f64,
    #[serde(rename = "TPS")]
    pub tps: f64,
    #[serde(rename = "RPS")]
    pub rps: f64,
    #[serde(rename = "Latency_Avg")]
    pub latency_avg: f64,
    #[serde(rename = "Latency_P50")]
    pub latency_p50: f64,
    #[serde(rename = "Latency_P90")]
    pub latency_p90: f64,
    #[serde(rename = "Latency_P99")]
    pub latency_p99: f64,
    #[serde(rename = "Engine_TPS")]
    pub engine_tps: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct RequestResult {
    pub success: bool,
    pub duration: f64,
    pub tokens: u64,
    pub engine_duration_ns: Option<u64>,
}
