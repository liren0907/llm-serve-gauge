import sys

from llm_serve_gauge import cli


def test_cli_local(monkeypatch):
    calls = {}

    class DummyLocal:
        def __init__(self, model_name):
            calls["model"] = model_name

        def run_benchmark(self, target_tokens):
            calls["target"] = target_tokens

    monkeypatch.setattr(cli, "LocalBenchmarkRunner", DummyLocal)

    monkeypatch.setattr(sys, "argv", ["prog", "local", "--model", "foo", "--target", "123"])
    cli.main()

    assert calls == {"model": "foo", "target": 123}


def test_cli_remote_run(monkeypatch):
    calls = {}

    class DummyRemote:
        def __init__(self, base_url, model_id):
            calls["base_url"] = base_url
            calls["model_id"] = model_id

        def list_models_and_set_first(self):
            calls["list_models"] = True
            return "auto"

        def run_benchmark(self, num_requests, concurrency):
            calls["run_benchmark"] = (num_requests, concurrency)

    monkeypatch.setattr(cli, "RemoteBenchmarkRunner", DummyRemote)

    monkeypatch.setattr(
        sys,
        "argv",
        [
            "prog",
            "remote",
            "--url",
            "http://example.com",
            "--model",
            "model-1",
            "run",
            "--requests",
            "3",
            "--concurrency",
            "2",
        ],
    )
    cli.main()

    assert calls["base_url"] == "http://example.com"
    assert calls["model_id"] == "model-1"
    assert calls["run_benchmark"] == (3, 2)
    assert "list_models" not in calls


def test_cli_remote_sweep(monkeypatch):
    calls = {}

    class DummyRemote:
        def __init__(self, base_url, model_id):
            calls["base_url"] = base_url
            calls["model_id"] = model_id

        def list_models_and_set_first(self):
            calls["list_models"] = True
            return "auto"

        def run_sweep(self, concurrency_levels, requests_per_level):
            calls["run_sweep"] = (concurrency_levels, requests_per_level)
            return [
                {"Concurrency": 1, "TPS": 10, "Latency_P50": 0.1, "Latency_P99": 0.2},
                {"Concurrency": 2, "TPS": 20, "Latency_P50": 0.2, "Latency_P99": 0.4},
            ]

    class DummyReporter:
        @staticmethod
        def save_to_csv(results, filename):
            calls["csv"] = (results, filename)

        @staticmethod
        def plot_concurrency_sweep(csv_filename, output_filename):
            calls["plot"] = (csv_filename, output_filename)

    monkeypatch.setattr(cli, "RemoteBenchmarkRunner", DummyRemote)
    monkeypatch.setattr(cli, "BenchmarkReporter", DummyReporter)

    monkeypatch.setattr(
        sys,
        "argv",
        [
            "prog",
            "remote",
            "--url",
            "http://example.com",
            "--model",
            "model-1",
            "sweep",
            "--levels",
            "1,2",
            "--requests-per-level",
            "5",
        ],
    )
    cli.main()

    assert calls["run_sweep"] == ([1, 2], 5)
    assert calls["csv"][1] == "benchmark_sweep_results.csv"
    assert calls["plot"] == ("benchmark_sweep_results.csv", "benchmark_sweep_plot.png")
