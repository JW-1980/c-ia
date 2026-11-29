// Rust — Benchmark Corpus: T1 HTTP + JSON filtering
// Task: Fetch a paginated JSON API, filter items where price > threshold, sum the total.

use serde::{Deserialize, Serialize};
use anyhow::Result;

#[derive(Debug, Deserialize, Serialize)]
struct Item {
    id: i64,
    price: f64,
    name: String,
}

async fn sum_over_threshold(url: &str, threshold: f64) -> Result<f64> {
    let response = reqwest::get(url).await?;
    let text = response.text().await?;
    let items: Vec<Item> = serde_json::from_str(&text)?;
    let total: f64 = items.iter()
        .filter(|item| item.price > threshold)
        .map(|item| item.price)
        .sum();
    Ok(total)
}
