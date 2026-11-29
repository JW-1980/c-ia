# Python — Benchmark Corpus: T3 Retry state machine
# Task: Fetch with exponential backoff, max 5 retries, emit NEXT on success or ASK on failure.

import asyncio
import httpx
from dataclasses import dataclass

@dataclass
class RetryResult:
    attempts: int
    status: int
    error: str

async def fetch_with_retry(url: str) -> RetryResult:
    max_attempts = 5
    backoff_ms = 1000
    async with httpx.AsyncClient() as client:
        for attempt in range(1, max_attempts + 1):
            try:
                resp = await client.get(url)
                if resp.status_code == 200:
                    return RetryResult(attempts=attempt, status=200, error="")
            except Exception:
                pass
            if attempt == max_attempts:
                return RetryResult(attempts=attempt, status=0, error="max_retries_exceeded")
            await asyncio.sleep(backoff_ms / 1000)
            backoff_ms *= 2
    return RetryResult(attempts=5, status=0, error="max_retries_exceeded")
