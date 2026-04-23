import asyncio
import signal
import time

from .engine import BenchmarkEngine
from .prompts import DEFAULT_PROMPTS
from .stats import max_val, mean, median, percentile
from .types import BenchmarkMetrics, RequestResult


class BenchmarkRunner:
    """Unified benchmark runner that works with any BenchmarkEngine."""

    def __init__(self, engine: BenchmarkEngine, custom_prompt: str | None = None):
        self.engine = engine
        if custom_prompt:
            self.prompts = [custom_prompt]
        else:
            self.prompts = list(DEFAULT_PROMPTS)

    async def run_benchmark(
        self, num_requests: int, concurrency: int, silent: bool = False
    ) -> BenchmarkMetrics:
        concurrency = max(1, concurrency)
        num_requests = max(1, num_requests)

        if not silent:
            print(f"\nStarting Benchmark")
            print(f"  Engine : {self.engine.name()}")
            print(f"  Model  : {self.engine.model_name()}")
            print(f"  Requests: {num_requests}, Concurrency: {concurrency}")
            print("=" * 60)

        semaphore = asyncio.Semaphore(concurrency)
        shutdown = False

        # Ctrl+C handler
        loop = asyncio.get_running_loop()
        original_handler = signal.getsignal(signal.SIGINT)

        def _on_sigint(sig, frame):
            nonlocal shutdown
            shutdown = True

        signal.signal(signal.SIGINT, _on_sigint)

        async def _run_one(request_num: int, prompt: str) -> RequestResult:
            if shutdown:
                return RequestResult(
                    success=False, duration=0.0, tokens=0, engine_duration_ns=None
                )

            async with semaphore:
                if shutdown:
                    return RequestResult(
                        success=False,
                        duration=0.0,
                        tokens=0,
                        engine_duration_ns=None,
                    )

                start = time.perf_counter()
                try:
                    result = await self.engine.send_request(prompt)
                    duration = time.perf_counter() - start
                    result.duration = duration

                    if not silent:
                        msg = f"Request {request_num}: {result.tokens} tokens in {duration:.2f}s"
                        if (
                            result.engine_duration_ns is not None
                            and result.engine_duration_ns > 0
                        ):
                            engine_tps = result.tokens / (
                                result.engine_duration_ns / 1e9
                            )
                            msg += f" (engine: {engine_tps:.2f} t/s)"
                        print(msg)

                    return result
                except Exception as err:
                    duration = time.perf_counter() - start
                    if not silent:
                        print(f"Request {request_num}: FAILED - {err}")
                    return RequestResult(
                        success=False,
                        duration=duration,
                        tokens=0,
                        engine_duration_ns=None,
                    )

        start_wall = time.perf_counter()

        tasks = []
        for i in range(num_requests):
            if shutdown:
                break
            prompt = self.prompts[i % len(self.prompts)]
            tasks.append(asyncio.create_task(_run_one(i + 1, prompt)))

        results = await asyncio.gather(*tasks)

        total_wall_time = time.perf_counter() - start_wall

        # Restore original signal handler
        signal.signal(signal.SIGINT, original_handler)

        metrics = self._compute_metrics(list(results), concurrency, total_wall_time)

        if not silent:
            self._print_results(metrics, shutdown)

        return metrics

    async def run_sweep(
        self, concurrency_levels: list[int], requests_per_level: int
    ) -> list[BenchmarkMetrics]:
        print(f"\nStarting Concurrency Sweep: {concurrency_levels}")
        print(f"  Engine : {self.engine.name()}")
        print(f"  Model  : {self.engine.model_name()}")
        print(f"  Requests per level: {requests_per_level}")
        print(
            f"{'Concurrency':<12} | {'TPS':<10} | {'P50 Latency':<12} | {'P99 Latency':<12} | {'Failed':<10}"
        )
        print("-" * 65)

        sweep_results = []
        for level in concurrency_levels:
            metrics = await self.run_benchmark(requests_per_level, level, silent=True)
            print(
                f"{level:<12} | {metrics.tps:<10.2f} | {metrics.latency_p50:<12.2f} | {metrics.latency_p99:<12.2f} | {metrics.failed_requests:<10}"
            )
            sweep_results.append(metrics)

        return sweep_results

    @staticmethod
    def _compute_metrics(
        results: list[RequestResult], concurrency: int, total_wall_time: float
    ) -> BenchmarkMetrics:
        successful = [r for r in results if r.success]

        total_tokens = sum(r.tokens for r in successful)
        latencies = [r.duration for r in successful]

        latency_avg = mean(latencies)
        latency_p50 = median(latencies)
        latency_p90 = percentile(latencies, 90.0) if len(latencies) >= 10 else latency_p50
        latency_p99 = (
            percentile(latencies, 99.0) if len(latencies) >= 100 else max_val(latencies)
        )

        tps = total_tokens / total_wall_time if total_wall_time > 0 else 0.0
        rps = len(successful) / total_wall_time if total_wall_time > 0 else 0.0

        # Compute engine TPS if available
        engine_durations = [
            (r.tokens, r.engine_duration_ns)
            for r in successful
            if r.engine_duration_ns is not None
        ]
        engine_tps = None
        if engine_durations:
            total_engine_tokens = sum(t for t, _ in engine_durations)
            total_engine_ns = sum(ns for _, ns in engine_durations)
            if total_engine_ns > 0:
                engine_tps = total_engine_tokens / (total_engine_ns / 1e9)

        return BenchmarkMetrics(
            concurrency=concurrency,
            total_requests=len(results),
            successful_requests=len(successful),
            failed_requests=len(results) - len(successful),
            total_tokens=total_tokens,
            total_wall_time=total_wall_time,
            tps=tps,
            rps=rps,
            latency_avg=latency_avg,
            latency_p50=latency_p50,
            latency_p90=latency_p90,
            latency_p99=latency_p99,
            engine_tps=engine_tps,
        )

    def _print_results(self, metrics: BenchmarkMetrics, interrupted: bool) -> None:
        print()
        print("=" * 60)
        if interrupted:
            print("BENCHMARK RESULTS (INTERRUPTED)")
        else:
            print("BENCHMARK RESULTS")
        print("=" * 60)
        print(f"Engine               : {self.engine.name()}")
        print(f"Model                : {self.engine.model_name()}")
        print(f"Concurrency          : {metrics.concurrency}")
        print(
            f"Requests             : {metrics.successful_requests} / {metrics.total_requests} succeeded"
        )
        print("-" * 60)
        print(f"Total Tokens         : {metrics.total_tokens}")
        print(f"Total Wall Time      : {metrics.total_wall_time:.2f} s")
        print(f"Throughput (TPS)     : {metrics.tps:.2f} tokens/sec")
        print(f"Request Rate (RPS)   : {metrics.rps:.2f} req/sec")
        if metrics.engine_tps is not None:
            print(f"Engine TPS (Pure)    : {metrics.engine_tps:.2f} tokens/sec")
        print("-" * 60)
        print(f"Latency Avg          : {metrics.latency_avg:.2f} s")
        print(f"Latency P50          : {metrics.latency_p50:.2f} s")
        print(f"Latency P90          : {metrics.latency_p90:.2f} s")
        print(f"Latency P99          : {metrics.latency_p99:.2f} s")
        if metrics.failed_requests > 0:
            print(f"Failed Requests      : {metrics.failed_requests}")
        print("=" * 60)
