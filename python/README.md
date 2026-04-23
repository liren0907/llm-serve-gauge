# LLMServeGauge (Python)

A Python CLI tool to benchmark LLM inference servers, supporting both local Ollama models and remote OpenAI-compatible endpoints.

## Prerequisites

This project is managed using [uv](https://github.com/astral-sh/uv). Please ensure you have it installed:

```bash
curl -LsSf https://astral.sh/uv/install.sh | sh
```

## Installation & Development

To sync dependencies and set up the environment:

```bash
uv sync --all-extras
```

## Usage

You can run the tool directly using `uv run`.

### Local Ollama Benchmark

Benchmark a local Ollama model:

```bash
uv run llm-serve-gauge local --model gemma:2b --target 5000
```

### Remote API Benchmark

Run a single load test against a remote OpenAI-compatible API:

```bash
uv run llm-serve-gauge remote --url http://localhost:8080 run --requests 50 --concurrency 4
```

### Concurrency Sweep

Run benchmarks across multiple concurrency levels:

```bash
uv run llm-serve-gauge remote --url http://localhost:8080 sweep --levels 1,2,4,8,16,32 --requests-per-level 30
```

### Running as a Module

You can also execute the module directly:

```bash
uv run python -m LLMServeGauge local --model gemma:2b --target 5000
```

## Features

- **Local Benchmarking**: optimized for Ollama.
- **Remote Benchmarking**: works with any OpenAI-compatible API (vLLM, KServe, TGI).
- **Concurrency Sweeps**: analyze performance throughput.
- **Plotting**: generate visualization charts (requires plotting extras).

## Dependencies

- `ollama`: Required for local benchmarking.
- `matplotlib`: Required for generating plots.

These are automatically managed via `uv sync --all-extras`.
