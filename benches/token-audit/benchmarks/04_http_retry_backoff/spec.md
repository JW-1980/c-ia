# Task 04 — Bounded HTTP Retry with Exponential Backoff

## Requirements
1. Perform an HTTP GET to `url` with at most `max_attempts` attempts (clamped/validated to `>= 1`) and initial delay `base_delay_ms`.
2. Inspect the HTTP status code:
   - `200..=299`: return response body immediately.
   - `429` or `>= 500` (retryable): if attempts remain, sleep `delay_ms`, double `delay_ms` (capped at `10_000` ms), and retry.
   - Other `4xx` (non-retryable client error): abort immediately without retrying and return `"client_error"`.
   - Network/transport error: treat as retryable until attempts are exhausted.
3. If all attempts fail, return `"retries_exhausted"`.
4. Include a test verifying immediate abort on `404` and success on `200`.
