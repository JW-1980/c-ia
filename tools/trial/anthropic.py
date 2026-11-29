"""Anthropic Messages API client for the trial harness (stdlib only).

Kept in its own module so the runner stays readable and so the key handling is
in exactly one place.

The key comes from, in order: an explicit `--key-file`, `ANTHROPIC_API_KEY` in
the environment, or `~/.anthropic_key` (chmod 600). It is never read from the
repository and never printed.

Why a file: each harness shell call is a fresh process, so an `export` in one
does not survive into the next. A file is the only route that works across
turns without the key entering the chat.
"""

from __future__ import annotations

import json
import os
import urllib.request
from pathlib import Path

ANTHROPIC_URL = "https://api.anthropic.com/v1/messages"
API_VERSION = "2023-06-01"


def read_key(explicit: str | None = None) -> str:
    if explicit:
        p = Path(explicit).expanduser()
        if not p.is_file():
            raise SystemExit(f"key file not found: {p}")
        return p.read_text().strip()

    env = os.environ.get("ANTHROPIC_API_KEY", "").strip()
    if env:
        return env

    # An explicit path in the environment: lets the key live anywhere the user
    # prefers, without it passing through a chat message.
    env_path = os.environ.get("ANTHROPIC_KEY_FILE", "").strip()
    if env_path:
        p = Path(env_path).expanduser()
        if p.is_file():
            return p.read_text().strip()
        raise SystemExit(f"ANTHROPIC_KEY_FILE is set but {p} does not exist")

    p = Path.home() / ".anthropic_key"
    if p.is_file():
        return p.read_text().strip()

    raise SystemExit(
        "no Anthropic key found. Put it in ~/.anthropic_key (chmod 600), or set "
        "ANTHROPIC_API_KEY in the same shell, or pass --key-file. Do not paste the "
        "key into the chat."
    )


def list_models(key: str, timeout: int = 60) -> list[dict]:
    """GET /v1/models — not billed by tokens, and the only reliable way to learn
    the exact model ids, which vendors rename faster than they change prices."""
    import urllib.error

    req = urllib.request.Request(
        "https://api.anthropic.com/v1/models",
        headers={"x-api-key": key, "anthropic-version": API_VERSION},
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            payload = json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:
        detail = e.read().decode(errors="replace")[:300]
        raise SystemExit(f"Anthropic API {e.code}: {detail}")
    return payload.get("data", [])


def build_request(
    prompt: str,
    system: str,
    api_model: str,
    max_tokens: int = 8000,
    cache: bool = True,
) -> dict:
    """The exact request body, so it can be inspected without sending it."""
    system_block: dict = {"type": "text", "text": system}
    if cache:
        # Cache the stable part (spec + language instruction). Turn 2+ of the same
        # task then reports cache_read_input_tokens instead of fresh input, which
        # is the bucket the whole cost model turns on.
        system_block["cache_control"] = {"type": "ephemeral"}
    return {
        "model": api_model,
        "max_tokens": max_tokens,
        "system": [system_block],
        "messages": [{"role": "user", "content": prompt}],
    }


def call(
    prompt: str,
    system: str,
    api_model: str,
    key: str,
    max_tokens: int = 8000,
    timeout: int = 600,
    cache: bool = True,
) -> dict:
    """One Messages API call, returned in the harness's JSON shape."""
    body = build_request(prompt, system, api_model, max_tokens, cache)
    req = urllib.request.Request(
        ANTHROPIC_URL,
        data=json.dumps(body).encode(),
        headers={
            "content-type": "application/json",
            "x-api-key": key,
            "anthropic-version": API_VERSION,
        },
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            payload = json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:  # type: ignore[attr-defined]
        detail = e.read().decode(errors="replace")[:400]
        raise SystemExit(f"Anthropic API {e.code}: {detail}")

    text = "".join(
        part.get("text", "") for part in payload.get("content", []) if part.get("type") == "text"
    )
    u = payload.get("usage", {})
    return {
        "type": "result",
        "result": text,
        "stop_reason": payload.get("stop_reason"),
        "usage": {
            "input_tokens": u.get("input_tokens", 0),
            "cache_creation_input_tokens": u.get("cache_creation_input_tokens", 0),
            "cache_read_input_tokens": u.get("cache_read_input_tokens", 0),
            "output_tokens": u.get("output_tokens", 0),
        },
    }
