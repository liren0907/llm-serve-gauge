use clap::Parser;
use llm_serve_gauge::{
    BenchmarkEngine, BenchmarkMetrics, BenchmarkReporter, BenchmarkRunner, OllamaEngine,
    OpenAIEngine,
    cli::{Cli, Mode, parse_levels},
};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    if cli.use_python {
        println!("Python bridge requested. Switching engine...");
        llm_serve_gauge::bridge::run_python_benchmark(&cli)?;
        return Ok(());
    }

    match cli.mode {
        Mode::Ollama(args) => {
            let engine = OllamaEngine::new(args.model, args.url)?;
            let runner = BenchmarkRunner::new(engine, args.prompt);
            run_benchmark_flow(
                &runner,
                args.requests,
                args.concurrency,
                args.sweep,
                &args.concurrency_levels,
                args.plot,
            )
            .await?;
        }
        Mode::Openai(args) => {
            let mut engine = OpenAIEngine::new(args.url, args.model)?;

            if engine.model_id_is_empty() {
                println!("Auto-detecting model...");
                if let Some(id) = engine.list_models_and_set_first().await {
                    println!("Found model: {}", id);
                } else {
                    println!("Could not detect model. Requests might fail.");
                }
            }

            let runner = BenchmarkRunner::new(engine, args.prompt);
            run_benchmark_flow(
                &runner,
                args.requests,
                args.concurrency,
                args.sweep,
                &args.concurrency_levels,
                args.plot,
            )
            .await?;
        }
    }

    Ok(())
}

async fn run_benchmark_flow<E: BenchmarkEngine + 'static>(
    runner: &BenchmarkRunner<E>,
    requests: usize,
    concurrency: usize,
    sweep: bool,
    concurrency_levels: &str,
    plot: bool,
) -> Result<Vec<BenchmarkMetrics>, Box<dyn Error>> {
    if sweep {
        let levels = parse_levels(concurrency_levels);
        let results = runner.run_sweep(levels, requests).await?;

        let csv_file = "benchmark_sweep_results.csv";
        let plot_file = "benchmark_sweep_plot.png";

        BenchmarkReporter::save_to_csv(&results, csv_file)?;
        BenchmarkReporter::plot_concurrency_sweep(csv_file, plot_file, plot)?;

        Ok(results)
    } else {
        let metrics = runner.run_benchmark(requests, concurrency, false).await?;
        Ok(vec![metrics])
    }
}
