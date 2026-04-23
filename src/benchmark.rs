use crate::engine::BenchmarkEngine;
use crate::prompts::DEFAULT_PROMPTS;
use crate::stats;
use crate::types::{BenchmarkMetrics, RequestResult};
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tokio::sync::Semaphore;

pub struct BenchmarkRunner<E: BenchmarkEngine> {
    engine: Arc<E>,
    prompts: Vec<String>,
}

impl<E: BenchmarkEngine + 'static> BenchmarkRunner<E> {
    pub fn new(engine: E, custom_prompt: Option<String>) -> Self {
        let prompts = if let Some(prompt) = custom_prompt {
            vec![prompt]
        } else {
            DEFAULT_PROMPTS.iter().map(|p| p.to_string()).collect()
        };

        Self {
            engine: Arc::new(engine),
            prompts,
        }
    }

    pub async fn run_benchmark(
        &self,
        num_requests: usize,
        concurrency: usize,
        silent: bool,
    ) -> Result<BenchmarkMetrics, Box<dyn Error>> {
        let concurrency = concurrency.max(1);
        let num_requests = num_requests.max(1);

        if !silent {
            println!("\nStarting Benchmark");
            println!("  Engine : {}", self.engine.name());
            println!("  Model  : {}", self.engine.model_name());
            println!("  Requests: {}, Concurrency: {}", num_requests, concurrency);
            println!("{}", "=".repeat(60));
        }

        let semaphore = Arc::new(Semaphore::new(concurrency));
        let shutdown = Arc::new(AtomicBool::new(false));

        // Set up Ctrl+C handler
        let shutdown_clone = shutdown.clone();
        let ctrl_c_handler = tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                shutdown_clone.store(true, Ordering::SeqCst);
            }
        });

        let mut tasks = Vec::with_capacity(num_requests);
        let start_wall = Instant::now();

        for i in 0..num_requests {
            if shutdown.load(Ordering::SeqCst) {
                break;
            }

            let permit = semaphore.clone().acquire_owned().await?;
            let engine = self.engine.clone();
            let prompt = self.prompts[i % self.prompts.len()].clone();
            let shutdown = shutdown.clone();
            let request_num = i + 1;

            let task = tokio::spawn(async move {
                let _permit = permit;

                if shutdown.load(Ordering::SeqCst) {
                    return RequestResult {
                        success: false,
                        duration: 0.0,
                        tokens: 0,
                        engine_duration_ns: None,
                    };
                }

                let start = Instant::now();
                let result = engine.send_request(&prompt).await;
                let duration = start.elapsed().as_secs_f64();

                match result {
                    Ok(response) => {
                        if !silent {
                            let mut msg = format!(
                                "Request {}: {} tokens in {:.2}s",
                                request_num, response.tokens, duration
                            );
                            if let Some(ns) = response.engine_duration_ns
                                && ns > 0
                            {
                                let engine_tps = response.tokens as f64 / (ns as f64 / 1e9);
                                msg.push_str(&format!(" (engine: {:.2} t/s)", engine_tps));
                            }
                            println!("{}", msg);
                        }
                        RequestResult {
                            success: true,
                            duration,
                            tokens: response.tokens,
                            engine_duration_ns: response.engine_duration_ns,
                        }
                    }
                    Err(err) => {
                        if !silent {
                            println!("Request {}: FAILED - {}", request_num, err);
                        }
                        RequestResult {
                            success: false,
                            duration,
                            tokens: 0,
                            engine_duration_ns: None,
                        }
                    }
                }
            });
            tasks.push(task);
        }

        let mut results: Vec<RequestResult> = Vec::with_capacity(tasks.len());
        for task in tasks {
            match task.await {
                Ok(res) => results.push(res),
                Err(_) => results.push(RequestResult {
                    success: false,
                    duration: 0.0,
                    tokens: 0,
                    engine_duration_ns: None,
                }),
            }
        }

        let total_wall_time = start_wall.elapsed().as_secs_f64();
        let interrupted = shutdown.load(Ordering::SeqCst);

        // Clean up Ctrl+C handler
        ctrl_c_handler.abort();

        let metrics = Self::compute_metrics(&results, concurrency, total_wall_time);

        if !silent {
            self.print_results(&metrics, interrupted);
        }

        Ok(metrics)
    }

    pub async fn run_sweep(
        &self,
        concurrency_levels: Vec<usize>,
        requests_per_level: usize,
    ) -> Result<Vec<BenchmarkMetrics>, Box<dyn Error>> {
        println!("\nStarting Concurrency Sweep: {:?}", concurrency_levels);
        println!("  Engine : {}", self.engine.name());
        println!("  Model  : {}", self.engine.model_name());
        println!("  Requests per level: {}", requests_per_level);
        println!(
            "{: <12} | {: <10} | {: <12} | {: <12} | {: <10}",
            "Concurrency", "TPS", "P50 Latency", "P99 Latency", "Failed"
        );
        println!("{}", "-".repeat(65));

        let mut sweep_results = Vec::with_capacity(concurrency_levels.len());
        for level in concurrency_levels {
            let metrics = self.run_benchmark(requests_per_level, level, true).await?;
            println!(
                "{: <12} | {: <10.2} | {: <12.2} | {: <12.2} | {: <10}",
                level,
                metrics.tps,
                metrics.latency_p50,
                metrics.latency_p99,
                metrics.failed_requests
            );
            sweep_results.push(metrics);
        }

        Ok(sweep_results)
    }

    fn compute_metrics(
        results: &[RequestResult],
        concurrency: usize,
        total_wall_time: f64,
    ) -> BenchmarkMetrics {
        let successful: Vec<&RequestResult> = results.iter().filter(|r| r.success).collect();

        let total_tokens: u64 = successful.iter().map(|r| r.tokens).sum();
        let latencies: Vec<f64> = successful.iter().map(|r| r.duration).collect();

        let latency_avg = stats::mean(&latencies);
        let latency_p50 = stats::median(&latencies);
        let latency_p90 = if latencies.len() >= 10 {
            stats::percentile(&latencies, 90.0)
        } else {
            latency_p50
        };
        let latency_p99 = if latencies.len() >= 100 {
            stats::percentile(&latencies, 99.0)
        } else {
            stats::max(&latencies)
        };

        let tps = if total_wall_time > 0.0 {
            total_tokens as f64 / total_wall_time
        } else {
            0.0
        };
        let rps = if total_wall_time > 0.0 {
            successful.len() as f64 / total_wall_time
        } else {
            0.0
        };

        // Compute engine TPS if the engine provides duration data
        let engine_durations: Vec<(u64, u64)> = successful
            .iter()
            .filter_map(|r| r.engine_duration_ns.map(|ns| (r.tokens, ns)))
            .collect();

        let engine_tps = if !engine_durations.is_empty() {
            let total_engine_tokens: u64 = engine_durations.iter().map(|(t, _)| t).sum();
            let total_engine_ns: u64 = engine_durations.iter().map(|(_, ns)| ns).sum();
            if total_engine_ns > 0 {
                Some(total_engine_tokens as f64 / (total_engine_ns as f64 / 1e9))
            } else {
                None
            }
        } else {
            None
        };

        BenchmarkMetrics {
            concurrency,
            total_requests: results.len(),
            successful_requests: successful.len(),
            failed_requests: results.len() - successful.len(),
            total_tokens,
            total_wall_time,
            tps,
            rps,
            latency_avg,
            latency_p50,
            latency_p90,
            latency_p99,
            engine_tps,
        }
    }

    fn print_results(&self, metrics: &BenchmarkMetrics, interrupted: bool) {
        println!("\n{}", "=".repeat(60));
        if interrupted {
            println!("BENCHMARK RESULTS (INTERRUPTED)");
        } else {
            println!("BENCHMARK RESULTS");
        }
        println!("{}", "=".repeat(60));
        println!("Engine               : {}", self.engine.name());
        println!("Model                : {}", self.engine.model_name());
        println!("Concurrency          : {}", metrics.concurrency);
        println!(
            "Requests             : {} / {} succeeded",
            metrics.successful_requests, metrics.total_requests
        );
        println!("{}", "-".repeat(60));
        println!("Total Tokens         : {}", metrics.total_tokens);
        println!("Total Wall Time      : {:.2} s", metrics.total_wall_time);
        println!("Throughput (TPS)     : {:.2} tokens/sec", metrics.tps);
        println!("Request Rate (RPS)   : {:.2} req/sec", metrics.rps);
        if let Some(engine_tps) = metrics.engine_tps {
            println!("Engine TPS (Pure)    : {:.2} tokens/sec", engine_tps);
        }
        println!("{}", "-".repeat(60));
        println!("Latency Avg          : {:.2} s", metrics.latency_avg);
        println!("Latency P50          : {:.2} s", metrics.latency_p50);
        println!("Latency P90          : {:.2} s", metrics.latency_p90);
        println!("Latency P99          : {:.2} s", metrics.latency_p99);
        if metrics.failed_requests > 0 {
            println!("Failed Requests      : {}", metrics.failed_requests);
        }
        println!("{}", "=".repeat(60));
    }
}
