use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub fn fetch_with_backoff(
    url: &str,
    max_attempts: u32,
    base_delay_ms: u64,
    get_fn: &dyn Fn(&str) -> Result<HttpResponse, String>,
    sleep_fn: &dyn Fn(u64),
) -> Result<String, String> {
    if max_attempts < 1 {
        return Err("invalid_max_attempts".to_string());
    }

    let mut delay_ms = base_delay_ms;
    for attempt in 0..max_attempts {
        match get_fn(url) {
            Ok(resp) if (200..300).contains(&resp.status) => return Ok(resp.body),
            Ok(resp) if resp.status == 429 || resp.status >= 500 => {}
            Ok(_) => return Err("client_error".to_string()),
            Err(_) => {}
        }

        if attempt + 1 < max_attempts {
            sleep_fn(delay_ms);
            delay_ms = delay_ms.saturating_mul(2).min(10_000);
        }
    }

    Err("retries_exhausted".to_string())
}

pub fn default_sleep(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_retry_fast_fail_and_ok() {
        let noop_sleep = |_: u64| {};
        let mock_404 = |_: &str| Ok(HttpResponse { status: 404, body: String::new() });
        assert_eq!(
            fetch_with_backoff("https://api.example.com/missing", 3, 100, &mock_404, &noop_sleep).unwrap_err(),
            "client_error"
        );
        let mock_200 = |_: &str| Ok(HttpResponse { status: 200, body: "ready".to_string() });
        assert_eq!(
            fetch_with_backoff("https://api.example.com/ok", 3, 100, &mock_200, &noop_sleep).unwrap(),
            "ready"
        );
    }
}
