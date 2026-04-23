import pytest

from llm_serve_gauge import remote_runner


class DummyResponse:
    status_code = 200

    def json(self):
        return {"usage": {"completion_tokens": 10}}


def test_run_benchmark_deterministic(monkeypatch):
    def fake_post(url, json, timeout):
        return DummyResponse()

    def fake_time():
        fake_time.current += 1.0
        return fake_time.current

    fake_time.current = -1.0

    monkeypatch.setattr(remote_runner.requests, "post", fake_post)
    monkeypatch.setattr(remote_runner.time, "time", fake_time)

    runner = remote_runner.RemoteBenchmarkRunner(base_url="http://example.com", model_id="test-model")
    metrics = runner.run_benchmark(num_requests=2, concurrency=1, silent=True)

    assert metrics["Failed"] == 0
    assert metrics["Concurrency"] == 1
    assert metrics["TPS"] == pytest.approx(4.0)
    assert metrics["RPS"] == pytest.approx(0.4)
    assert metrics["Latency_Avg"] == pytest.approx(1.0)
    assert metrics["Latency_P50"] == pytest.approx(1.0)
    assert metrics["Latency_P90"] == pytest.approx(1.0)
    assert metrics["Latency_P99"] == pytest.approx(1.0)
