import csv

from llm_serve_gauge.reporting import BenchmarkReporter


def test_save_to_csv_creates_file(tmp_path):
    results = [
        {"Concurrency": 1, "TPS": 10.5, "Latency_P50": 0.1},
        {"Concurrency": 2, "TPS": 19.0, "Latency_P50": 0.2},
    ]
    output = tmp_path / "results.csv"

    BenchmarkReporter.save_to_csv(results, filename=str(output))

    with output.open(newline="") as handle:
        rows = list(csv.reader(handle))

    assert rows[0] == ["Concurrency", "TPS", "Latency_P50"]
    assert rows[1] == ["1", "10.5", "0.1"]
    assert rows[2] == ["2", "19.0", "0.2"]
