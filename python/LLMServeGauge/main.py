import argparse
import asyncio

from .benchmark import BenchmarkRunner
from .engine import OllamaEngine, OpenAIEngine
from .reporting import BenchmarkReporter


def parse_levels(levels: str) -> list[int]:
    """Parse comma-separated concurrency levels string into a list."""
    return [int(x.strip()) for x in levels.split(",") if x.strip().isdigit() and int(x.strip()) > 0]


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="LLM Serve Gauge - Unified LLM Benchmark Tool")
    subparsers = parser.add_subparsers(dest="mode", required=True, help="Benchmark mode")

    # --- Ollama ---
    ollama_parser = subparsers.add_parser("ollama", help="Run benchmark on Ollama")
    ollama_parser.add_argument("--model", type=str, required=True, help="Ollama model name (e.g., gemma:2b)")
    ollama_parser.add_argument("--url", type=str, default=None, help="Ollama base URL (default: http://localhost:11434)")
    ollama_parser.add_argument("--prompt", type=str, default=None, help="Custom prompt to use")
    ollama_parser.add_argument("--requests", type=int, default=10, help="Total number of requests (default: 10)")
    ollama_parser.add_argument("--concurrency", type=int, default=1, help="Concurrency level (default: 1)")
    ollama_parser.add_argument("--sweep", action="store_true", help="Enable concurrency sweep mode")
    ollama_parser.add_argument("--concurrency-levels", type=str, default="1,2,4,8,16", help="Comma-separated concurrency levels (with --sweep)")
    ollama_parser.add_argument("--plot", action="store_true", help="Generate plot (with --sweep)")

    # --- OpenAI ---
    openai_parser = subparsers.add_parser("openai", help="Run benchmark on OpenAI-compatible API")
    openai_parser.add_argument("--url", type=str, required=True, help="Base URL (e.g., http://localhost:8080)")
    openai_parser.add_argument("--model", type=str, default=None, help="Model ID (auto-detects if omitted)")
    openai_parser.add_argument("--prompt", type=str, default=None, help="Custom prompt to use")
    openai_parser.add_argument("--requests", type=int, default=10, help="Total number of requests (default: 10)")
    openai_parser.add_argument("--concurrency", type=int, default=1, help="Concurrency level (default: 1)")
    openai_parser.add_argument("--sweep", action="store_true", help="Enable concurrency sweep mode")
    openai_parser.add_argument("--concurrency-levels", type=str, default="1,2,4,8,16", help="Comma-separated concurrency levels (with --sweep)")
    openai_parser.add_argument("--plot", action="store_true", help="Generate plot (with --sweep)")

    return parser


async def async_main() -> None:
    parser = build_parser()
    args = parser.parse_args()

    if args.mode == "ollama":
        engine = OllamaEngine(model=args.model, base_url=args.url)
        runner = BenchmarkRunner(engine, custom_prompt=args.prompt)
        await run_benchmark_flow(
            runner, args.requests, args.concurrency, args.sweep, args.concurrency_levels, args.plot
        )

    elif args.mode == "openai":
        engine = OpenAIEngine(base_url=args.url, model_id=args.model)

        if engine.model_id_is_empty():
            print("Auto-detecting model...")
            found = await engine.list_models_and_set_first()
            if found:
                print(f"Found model: {found}")
            else:
                print("Could not detect model. Requests might fail.")

        runner = BenchmarkRunner(engine, custom_prompt=args.prompt)
        await run_benchmark_flow(
            runner, args.requests, args.concurrency, args.sweep, args.concurrency_levels, args.plot
        )


async def run_benchmark_flow(
    runner: BenchmarkRunner,
    requests: int,
    concurrency: int,
    sweep: bool,
    concurrency_levels: str,
    plot: bool,
) -> None:
    if sweep:
        levels = parse_levels(concurrency_levels)
        results = await runner.run_sweep(levels, requests)

        csv_file = "benchmark_sweep_results.csv"
        plot_file = "benchmark_sweep_plot.png"

        BenchmarkReporter.save_to_csv(results, csv_file)
        BenchmarkReporter.plot_concurrency_sweep(csv_file, plot_file, plot)
    else:
        await runner.run_benchmark(requests, concurrency, silent=False)


def main() -> None:
    asyncio.run(async_main())
