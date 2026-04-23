# LLM Serve Gauge

A unified LLM benchmarking tool written in Rust for measuring the performance of Large Language Model serving endpoints.

## Features

- **Unified Benchmark Engine**: Same metrics and benchmarking logic for all LLM backends
- **Ollama Support**: Benchmark Ollama models with pure engine TPS reporting
- **OpenAI-compatible API Support**: Load test any OpenAI-compatible endpoint (KServe, vLLM, TGI, etc.)
- **Concurrency Control**: Configurable concurrent request levels via semaphore
- **Concurrency Sweep**: Test performance across multiple concurrency levels
- **CSV Export**: Save benchmark results to CSV files
- **Plot Generation**: Generate throughput and latency charts (via `--plot` flag)
- **Graceful Shutdown**: Ctrl+C handling with partial results reporting
- **Python Bridge**: Optional `--use-python` flag to run the Python implementation

## Installation

### From Source

```bash
git clone https://github.com/your-repo/llm-serve-gauge.git
cd llm-serve-gauge
cargo build --release
```

The binary will be available at `target/release/llm-serve-gauge`.

## Usage

Both `ollama` and `openai` subcommands share the same benchmark options (`--requests`, `--concurrency`, `--sweep`, `--plot`). The only difference is the connection parameters.

### Ollama Benchmark

```bash
# Basic usage (10 requests, sequential)
llm-serve-gauge ollama --model gemma:2b

# With concurrency
llm-serve-gauge ollama --model llama3:8b --requests 20 --concurrency 2

# With custom prompt
llm-serve-gauge ollama --model mistral:7b --prompt "Explain quantum computing"

# With custom Ollama URL
llm-serve-gauge ollama --model gemma:2b --url http://192.168.1.100:11434

# Concurrency sweep with plot
llm-serve-gauge ollama --model gemma:2b --requests 10 --sweep --plot
```

### OpenAI-compatible API Benchmark

```bash
# Basic usage (auto-detect model)
llm-serve-gauge openai --url http://localhost:8080

# With specific model and concurrency
llm-serve-gauge openai --url http://localhost:8080 --model meta-llama/Llama-3-8B --requests 100 --concurrency 10

# Concurrency sweep
llm-serve-gauge openai --url http://localhost:8080 --sweep

# Custom sweep levels with plot
llm-serve-gauge openai --url http://localhost:8080 --requests 50 --sweep --concurrency-levels 1,5,10,20,50 --plot
```

### CLI Reference

```text
llm-serve-gauge [--use-python]
├── ollama --model <MODEL> [options]
└── openai --url <URL> [--model MODEL] [options]
```

#### Ollama-specific Options

| Option | Description | Default |
|--------|-------------|---------|
| `--model <MODEL>` | Ollama model name (required) | - |
| `--url <URL>` | Ollama base URL | `http://localhost:11434` |

#### OpenAI-specific Options

| Option | Description | Default |
|--------|-------------|---------|
| `--url <URL>` | Base URL (required) | - |
| `--model <MODEL>` | Model ID (auto-detects via `/v1/models` if omitted) | - |

#### Shared Benchmark Options (both subcommands)

| Option | Description | Default |
|--------|-------------|---------|
| `--requests <N>` | Total requests (or requests per level with `--sweep`) | 10 |
| `--concurrency <N>` | Concurrent request level (ignored with `--sweep`) | 1 |
| `--prompt <PROMPT>` | Custom prompt to use | Built-in prompts |
| `--sweep` | Enable concurrency sweep mode | false |
| `--concurrency-levels <LEVELS>` | Comma-separated concurrency levels (with `--sweep`) | 1,2,4,8,16 |
| `--plot` | Generate a throughput/latency chart (with `--sweep`) | false |

Sweep results are automatically saved to:
- `benchmark_sweep_results.csv` — Raw data
- `benchmark_sweep_plot.png` — Chart (only if `--plot` is used)

## Output Metrics

Both engines produce the same unified metrics:

| Metric | Description |
|--------|-------------|
| **TPS** | Tokens per second (wall clock throughput) |
| **RPS** | Requests per second |
| **Latency Avg** | Mean request latency |
| **Latency P50** | Median latency |
| **Latency P90** | 90th percentile latency |
| **Latency P99** | 99th percentile latency |
| **Engine TPS** | Pure model generation speed (Ollama only, from `eval_duration`) |
| **Failed** | Number of failed requests |

## Examples

### Single Benchmark Run

```text
$ llm-serve-gauge ollama --model llama3:8b --requests 5

Starting Benchmark
  Engine : ollama
  Model  : llama3:8b
  Requests: 5, Concurrency: 1
============================================================
Request 1: 487 tokens in 11.50s (engine: 42.35 t/s)
Request 2: 512 tokens in 11.87s (engine: 43.12 t/s)
Request 3: 498 tokens in 11.62s (engine: 42.88 t/s)
Request 4: 501 tokens in 11.71s (engine: 42.78 t/s)
Request 5: 510 tokens in 11.80s (engine: 43.22 t/s)

============================================================
BENCHMARK RESULTS
============================================================
Engine               : ollama
Model                : llama3:8b
Concurrency          : 1
Requests             : 5 / 5 succeeded
------------------------------------------------------------
Total Tokens         : 2508
Total Wall Time      : 58.50 s
Throughput (TPS)     : 42.87 tokens/sec
Request Rate (RPS)   : 0.09 req/sec
Engine TPS (Pure)    : 42.87 tokens/sec
------------------------------------------------------------
Latency Avg          : 11.70 s
Latency P50          : 11.71 s
Latency P90          : 11.87 s
Latency P99          : 11.87 s
============================================================
```

### Concurrency Sweep

```text
$ llm-serve-gauge openai --url http://localhost:8080 --sweep --concurrency-levels 1,2,4,8

Starting Concurrency Sweep: [1, 2, 4, 8]
  Engine : openai
  Model  : meta-llama/Llama-3-8B
  Requests per level: 10
Concurrency  | TPS        | P50 Latency  | P99 Latency  | Failed
-----------------------------------------------------------------
1            | 15.23      | 2.45         | 3.12         | 0
2            | 28.67      | 2.61         | 3.89         | 0
4            | 52.34      | 2.89         | 4.56         | 0
8            | 89.12      | 3.45         | 6.78         | 0

Results saved to benchmark_sweep_results.csv
```

## Library Usage

```rust
use llm_serve_gauge::{BenchmarkRunner, OllamaEngine, OpenAIEngine};

// Ollama benchmark
let engine = OllamaEngine::new("gemma:2b".to_string(), None)?;
let runner = BenchmarkRunner::new(engine, None);
let metrics = runner.run_benchmark(10, 1, false).await?;

// OpenAI-compatible API benchmark
let mut engine = OpenAIEngine::new("http://localhost:8080".to_string(), None)?;
engine.list_models_and_set_first().await;
let runner = BenchmarkRunner::new(engine, None);
let metrics = runner.run_benchmark(50, 4, false).await?;
```

## Architecture

The tool uses a unified engine/runner architecture:

- **`BenchmarkEngine` trait** — abstracts the HTTP transport layer (what endpoint to call, what payload to send, how to parse the response)
  - `OllamaEngine` — Ollama's `/api/chat` endpoint
  - `OpenAIEngine` — OpenAI-compatible `/v1/chat/completions` endpoint
- **`BenchmarkRunner<E>`** — generic runner that handles all benchmarking logic: concurrency control (via tokio semaphore), latency tracking, percentile calculation, sweep mode, Ctrl+C graceful shutdown, and result reporting
- **`BenchmarkReporter`** — CSV export and chart generation (via plotters)

## Python Implementation

An alternative Python implementation is available in `python/`. Use the `--use-python` flag to run it:

```bash
llm-serve-gauge --use-python ollama --model gemma:2b --requests 5
```

See `DEVELOPMENT_PLAN_PYTHON.md` for the Python alignment roadmap.

## License

MIT
