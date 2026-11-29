// Rust — Benchmark Corpus: T4 Auth check + pagination + HMAC
// Task: Verify a JWT, list paginated resources, compute a signed response.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Page {
    items: Vec<String>,
    next_offset: i64,
}

async fn auth_paginated_request(
    token: &str,
    offset: i64,
    secret: &str,
) -> Result<Page> {
    let claims = verify_jwt(token, secret)?;
    let resp = reqwest::Client::new()
        .post("https://api.example/items")
        .header("Authorization", format!("Bearer {}", token))
        .body(format!("Offset: {}", offset))
        .send()
        .await?;
    let page: Page = resp.json().await?;
    let sig_input = format!("user={}&offset={}&sig=", claims.sub, offset);
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())?;
    mac.update(sig_input.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    let signed = format!("{}{}", sig_input, sig);
    reqwest::Client::new()
        .post("https://api.example/sign")
        .body(signed)
        .send()
        .await?;
    Ok(page)
}
