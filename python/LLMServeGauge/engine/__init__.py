from abc import ABC, abstractmethod

from ..types import RequestResult


class BenchmarkEngine(ABC):
    """Abstraction over different LLM serving backends.

    Each engine only needs to know how to send one request and parse the response.
    All benchmarking logic (concurrency, metrics, sweep) lives in BenchmarkRunner.
    """

    @abstractmethod
    async def send_request(self, prompt: str) -> RequestResult:
        """Send a single request to the LLM and return the result."""
        ...

    @abstractmethod
    def name(self) -> str:
        """Engine name (e.g. 'ollama' or 'openai')."""
        ...

    @abstractmethod
    def model_name(self) -> str:
        """Model identifier."""
        ...


from .ollama import OllamaEngine  # noqa: E402
from .openai import OpenAIEngine  # noqa: E402

__all__ = ["BenchmarkEngine", "OllamaEngine", "OpenAIEngine"]
