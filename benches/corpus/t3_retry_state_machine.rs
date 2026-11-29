// Rust — Benchmark Corpus: T3 Retry state machine
// Task: Fetch with exponential backoff, max 5 retries, emit NEXT on success or ASK on failure.

use std::time::Duration;
use anyhow::Result;

#[derive(Debug)]
struct RetryResult {
    attempts: i64,
    status: i64,
    error: String,
}

async fn fetch_with_retry(client: &reqwest::Client, url: &str) -> Result<RetryResult> {
    let max_attempts = 5;
    let mut backoff_ms = 1000u64;

    for attempt in 1..=max_attempts {
        match client.get(url).send().await {
            Ok(resp) if resp.status().as_u16() == 200 => {
                return Ok(RetryResult {
                    attempts: attempt as i64,
                    status: 200,
                    error: String::new(),
                });
            }
            _ => {
                if attempt == max_attempts {
                    return Ok(RetryResult {
                        attempts: attempt as i64,
                        status: 0,
                        error: "max_retries_exceeded".to_string(),
                    });
                }
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms *= 2;
            }
        }
    }
    unreachable!()
}
