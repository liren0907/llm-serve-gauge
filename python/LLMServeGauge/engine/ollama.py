import httpx

from . import BenchmarkEngine
from ..types import RequestResult


class OllamaEngine(BenchmarkEngine):
    """Engine for Ollama's /api/chat endpoint."""

    def __init__(self, model: str, base_url: str | None = None):
        self._model = model
        self._base_url = (base_url or "http://localhost:11434").rstrip("/")
        self._client = httpx.AsyncClient(timeout=300.0)

    async def send_request(self, prompt: str) -> RequestResult:
        url = f"{self._base_url}/api/chat"
        payload = {
            "model": self._model,
            "messages": [{"role": "user", "content": prompt}],
            "options": {"num_predict": -1},
            "stream": False,
        }

        resp = await self._client.post(url, json=payload)
        resp.raise_for_status()
        data = resp.json()

        eval_count = data.get("eval_count", 0)
        eval_duration = data.get("eval_duration", 0)

        if eval_count == 0:
            raise ValueError("received 0 tokens in response")

        return RequestResult(
            success=True,
            duration=0.0,  # filled by runner
            tokens=eval_count,
            engine_duration_ns=eval_duration,
        )

    def name(self) -> str:
        return "ollama"

    def model_name(self) -> str:
        return self._model
