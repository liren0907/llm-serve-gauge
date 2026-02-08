# LLM Serve Gauge

A unified LLM benchmarking tool written in Rust for measuring the performance of Large Language Model serving endpoints.

## Features

- **Ollama Benchmarking**: Measure tokens-per-second (TPS) for Ollama models
- **OpenAI-compatible API Benchmarking**: Load test OpenAI-compatible APIs (KServe, vLLM, TGI, etc.)
- **Concurrency Sweep**: Test performance across multiple concurrency levels
- **CSV Export**: Save benchmark results to CSV files
- **Plot Generation**: Generate throughput and latency charts (via `--plot` flag)
- **Graceful Shutdown**: Ctrl+C handling with partial results reporting

## Installation

### From Source

```bash
git clone https://github.com/your-repo/llm-serve-gauge.git
cd llm-serve-gauge
cargo build --release
```

The binary will be available at `target/release/llm-serve-gauge`.

## Usage

### Ollama Benchmark

Benchmark an Ollama model by generating tokens until reaching a target count.

```bash
# Basic usage
llm-serve-gauge ollama --model gemma:2b

# With custom target tokens
llm-serve-gauge ollama --model llama3:8b --target 5000

# With custom prompt
llm-serve-gauge ollama --model mistral:7b --prompt "Explain quantum computing"

# With custom Ollama URL
llm-serve-gauge ollama --model gemma:2b --url http://192.168.1.100:11434
```

#### Ollama Options

| Option | Description | Default |
|--------|-------------|---------|
| `--model <MODEL>` | Ollama model name (required) | - |
| `--target <TARGET>` | Target total tokens to generate | 1000 |
| `--prompt <PROMPT>` | Custom prompt to use | Built-in prompts |
| `--url <URL>` | Ollama base URL | http://localhost:11434 |

### OpenAI-compatible API Benchmark (KServe, vLLM, TGI, etc.)

Benchmark OpenAI-compatible API endpoints.

#### Single Load Test

```bash
# Basic usage (auto-detect model)
llm-serve-gauge openai --url http://localhost:8080 run

# With specific model
llm-serve-gauge openai --url http://localhost:8080 --model meta-llama/Llama-3-8B run

# With custom requests and concurrency
llm-serve-gauge openai --url http://localhost:8080 run --requests 100 --concurrency 10
```

#### Concurrency Sweep

Run benchmarks across multiple concurrency levels to find optimal throughput. Use the `--sweep` flag on the `run` command.

```bash
# Default sweep (1, 2, 4, 8, 16 concurrency)
llm-serve-gauge openai --url http://localhost:8080 run --sweep

# Custom concurrency levels
llm-serve-gauge openai --url http://localhost:8080 run --sweep --concurrency-levels 1,5,10,20,50

# More requests per level for accuracy
llm-serve-gauge openai --url http://localhost:8080 run --requests 50 --sweep

# Generate a plot of the results
llm-serve-gauge openai --url http://localhost:8080 run --sweep --plot
```

#### Run Options

| Option | Description | Default |
|--------|-------------|---------|
| `--requests <N>` | Total requests (or requests per level with `--sweep`) | 10 |
| `--concurrency <N>` | Concurrent request level (ignored with `--sweep`) | 1 |
| `--sweep` | Enable concurrency sweep mode | false |
| `--concurrency-levels <LEVELS>` | Comma-separated concurrency levels (with `--sweep`) | 1,2,4,8,16 |
| `--plot` | Generate a throughput/latency chart (with `--sweep`) | false |

Sweep results are automatically saved to:
- `benchmark_sweep_results.csv` - Raw data
- `benchmark_sweep_plot.png` - Chart (only if `--plot` is used)

## Output Metrics

### Ollama Benchmark

- **Total Tokens Generated**: Number of tokens produced
- **Total Wall Time**: End-to-end elapsed time
- **Model Gen Speed (Pure)**: TPS from model's eval_duration
- **End-to-End Speed (Wall)**: TPS including network/API overhead

### OpenAI Benchmark

- **TPS (Tokens Per Second)**: Total throughput
- **RPS (Requests Per Second)**: Request throughput
- **Latency P50**: Median latency
- **Latency P90**: 90th percentile latency
- **Latency P99**: 99th percentile latency
- **Failed**: Number of failed requests

## Examples

### Benchmark Ollama Model

```bash
$ llm-serve-gauge ollama --model llama3:8b --target 2000

Starting Local Benchmark
  Model: llama3:8b
  Target Tokens: 2000
============================================================
Iteration 1: Generated 487 tokens. TPS: 42.35 | Progress: 487/2000 (24.4%) | Elapsed: 11.50s
Iteration 2: Generated 512 tokens. TPS: 43.12 | Progress: 999/2000 (50.0%) | Elapsed: 11.87s
...

============================================================
LOCAL BENCHMARK RESULTS
============================================================
Total Tokens Generated  : 2048
Total Wall Time         : 48.23 s
------------------------------------------------------------
Model Gen Speed (Pure)  : 42.87 tokens/sec
End-to-End Speed (Wall) : 42.46 tokens/sec
============================================================
```

### Concurrency Sweep on KServe

```bash
$ llm-serve-gauge openai --url http://kserve.example.com:8080 run --sweep --concurrency-levels 1,2,4,8

Starting Concurrency Sweep: [1, 2, 4, 8]
Concurrency  | TPS        | P50 Latency  | P99 Latency
------------------------------------------------------------
1            | 15.23      | 2.45         | 3.12
2            | 28.67      | 2.61         | 3.89
4            | 52.34      | 2.89         | 4.56
8            | 89.12      | 3.45         | 6.78

Results saved to benchmark_sweep_results.csv
```

## Library Usage

This crate can also be used as a library:

```rust
use llm_serve_gauge::{LocalBenchmarkRunner, RemoteBenchmarkRunner};

// Ollama benchmark
let runner = LocalBenchmarkRunner::new("gemma:2b".to_string(), None)?;
let results = runner.run_benchmark(1000, None).await?;

// OpenAI-compatible API benchmark
let mut runner = RemoteBenchmarkRunner::new("http://localhost:8080".to_string(), None)?;
runner.list_models_and_set_first().await;
let metrics = runner.run_benchmark(10, 4, false).await?;
```

## License

MIT
