# Python — Benchmark Corpus: T4 Auth check + pagination + HMAC
# Task: Verify a JWT, list paginated resources, compute a signed response.

import hmac
import hashlib
import httpx
from dataclasses import dataclass
import jwt

@dataclass
class Page:
    items: list[str]
    next_offset: int

async def auth_paginated_request(token: str, offset: int, secret: str) -> Page:
    claims = jwt.decode(token, secret, algorithms=["HS256"])
    async with httpx.AsyncClient() as client:
        resp = await client.post(
            "https://api.example/items",
            headers={"Authorization": f"Bearer {token}"},
            content=f"Offset: {offset}",
        )
        resp.raise_for_status()
        page = resp.json()
    sig_input = f"user={claims['sub']}&offset={offset}&sig="
    sig = hmac.new(secret.encode(), sig_input.encode(), hashlib.sha256).hexdigest()
    signed = sig_input + sig
    await client.post("https://api.example/sign", content=signed)
    return Page(**page)
