import httpx

from . import BenchmarkEngine
from ..types import RequestResult


def join_base_url(base_url: str, path: str) -> str:
    """Normalize base URL + path, deduplicating /v1 prefix."""
    base = base_url.rstrip("/")
    if base.endswith("/v1") and path.startswith("/v1/"):
        base = base.removesuffix("/v1")
    return f"{base}{path}"


class OpenAIEngine(BenchmarkEngine):
    """Engine for OpenAI-compatible /v1/chat/completions endpoints."""

    def __init__(self, base_url: str, model_id: str | None = None):
        self._base_url = base_url.rstrip("/")
        self._model_id = model_id or ""
        self._client = httpx.AsyncClient(timeout=300.0)

    def model_id_is_empty(self) -> bool:
        return not self._model_id

    async def list_models_and_set_first(self) -> str | None:
        """Auto-detect model by calling /v1/models and picking the first one."""
        url = join_base_url(self._base_url, "/v1/models")
        try:
            resp = await self._client.get(url)
            if resp.status_code != 200:
                print(f"Failed to list models: HTTP {resp.status_code}")
                return None
            data = resp.json()
            items = data.get("data", [])
            if items:
                self._model_id = items[0]["id"]
                return self._model_id
        except Exception as e:
            print(f"Failed to list models: {e}")
        return None

    async def send_request(self, prompt: str) -> RequestResult:
        url = join_base_url(self._base_url, "/v1/chat/completions")
        payload = {
            "model": self._model_id,
            "messages": [{"role": "user", "content": prompt}],
            "max_tokens": 1024,
            "stream": False,
        }

        resp = await self._client.post(url, json=payload)
        resp.raise_for_status()
        data = resp.json()

        tokens = data.get("usage", {}).get("completion_tokens", 0)

        return RequestResult(
            success=True,
            duration=0.0,  # filled by runner
            tokens=tokens,
            engine_duration_ns=None,
        )

    def name(self) -> str:
        return "openai"

    def model_name(self) -> str:
        return self._model_id
