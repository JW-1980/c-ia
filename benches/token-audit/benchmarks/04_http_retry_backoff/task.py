from dataclasses import dataclass
import time
from typing import Callable


@dataclass(frozen=True)
class HttpResponse:
    status: int
    body: str


def fetch_with_backoff(
    url: str,
    max_attempts: int,
    base_delay_ms: int,
    get_fn: Callable[[str], HttpResponse],
    sleep_fn: Callable[[int], None] = lambda ms: time.sleep(ms / 1000.0),
) -> str:
    if max_attempts < 1:
        raise ValueError("invalid_max_attempts")

    delay_ms = base_delay_ms
    for attempt in range(max_attempts):
        try:
            resp = get_fn(url)
            if 200 <= resp.status < 300:
                return resp.body
            if not (resp.status == 429 or resp.status >= 500):
                raise RuntimeError("client_error")
        except RuntimeError:
            raise
        except Exception:
            pass

        if attempt + 1 < max_attempts:
            sleep_fn(delay_ms)
            delay_ms = min(delay_ms * 2, 10_000)

    raise RuntimeError("retries_exhausted")


def test_verify_retry_fast_fail_and_ok() -> None:
    try:
        fetch_with_backoff(
            "https://api.example.com/missing",
            3,
            100,
            lambda _: HttpResponse(404, ""),
            lambda _: None,
        )
        assert False, "expected client_error"
    except RuntimeError as exc:
        assert str(exc) == "client_error"

    body = fetch_with_backoff(
        "https://api.example.com/ok",
        3,
        100,
        lambda _: HttpResponse(200, "ready"),
        lambda _: None,
    )
    assert body == "ready"
