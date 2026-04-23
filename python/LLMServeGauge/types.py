from dataclasses import dataclass, asdict
from typing import Optional


@dataclass
class RequestResult:
    success: bool
    duration: float  # seconds
    tokens: int
    engine_duration_ns: Optional[int] = None


@dataclass
class BenchmarkMetrics:
    concurrency: int
    total_requests: int
    successful_requests: int
    failed_requests: int
    total_tokens: int
    total_wall_time: float
    tps: float  # tokens/sec (wall clock)
    rps: float  # requests/sec
    latency_avg: float
    latency_p50: float
    latency_p90: float
    latency_p99: float
    engine_tps: Optional[float] = None  # pure model TPS (Ollama only)

    # CSV column names matching Rust output
    CSV_COLUMNS = [
        "Concurrency",
        "Total_Requests",
        "Successful",
        "Failed",
        "Total_Tokens",
        "Wall_Time",
        "TPS",
        "RPS",
        "Latency_Avg",
        "Latency_P50",
        "Latency_P90",
        "Latency_P99",
        "Engine_TPS",
    ]

    def to_csv_dict(self) -> dict:
        """Convert to dict with CSV column names matching Rust output."""
        return dict(zip(self.CSV_COLUMNS, asdict(self).values()))
