# Python — Benchmark Corpus: T1 HTTP + JSON filtering
# Task: Fetch a paginated JSON API, filter items where price > threshold, sum the total.

import httpx
import json

async def sum_over_threshold(url: str, threshold: float) -> float:
    async with httpx.AsyncClient() as client:
        response = await client.get(url)
        response.raise_for_status()
        items = response.json()
    return sum(item["price"] for item in items if item["price"] > threshold)
