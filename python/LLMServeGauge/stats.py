"""Statistics functions matching the Rust stats.rs implementation."""

import math


def mean(values: list[float]) -> float:
    if not values:
        return 0.0
    return sum(values) / len(values)


def max_val(values: list[float]) -> float:
    if not values:
        return 0.0
    return max(values)


def percentile(values: list[float], p: float) -> float:
    if not values:
        return 0.0
    if len(values) == 1:
        return values[0]

    sorted_vals = sorted(values)
    rank = (p / 100.0) * (len(sorted_vals) - 1)
    lower = math.floor(rank)
    upper = math.ceil(rank)

    if lower == upper:
        return sorted_vals[lower]

    weight = rank - lower
    return sorted_vals[lower] + (sorted_vals[upper] - sorted_vals[lower]) * weight


def median(values: list[float]) -> float:
    return percentile(values, 50.0)
