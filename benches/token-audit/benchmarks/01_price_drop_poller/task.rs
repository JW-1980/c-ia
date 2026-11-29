use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::thread;

#[derive(Debug, Clone, Deserialize)]
pub struct PriceItem {
    pub sku: String,
    pub price_cents: i64,
}

#[derive(Debug, Clone)]
pub struct StoredPrice {
    pub price_cents: i64,
    pub last_alerted_cents: i64,
}

#[derive(Debug, Serialize)]
pub struct DropAlert<'a> {
    pub sku: &'a str,
    pub old_cents: i64,
    pub new_cents: i64,
}

pub fn fetch_store_feed(url: &str) -> Result<Vec<PriceItem>, String> {
    let resp = reqwest::blocking::get(url).map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("http_{}", resp.status().as_u16()));
    }
    let body = resp.text().map_err(|e| e.to_string())?;
    serde_json::from_str::<Vec<PriceItem>>(&body).map_err(|e| e.to_string())
}

pub fn process_price_item(
    conn: &Connection,
    item: &PriceItem,
    webhook_url: &str,
    post_alert: &dyn Fn(&str, &str) -> Result<(), String>,
) -> Result<i64, String> {
    let existing: Option<StoredPrice> = conn
        .query_row(
            "SELECT price_cents, last_alerted_cents FROM prices WHERE sku = ?1",
            params![item.sku],
            |row| {
                Ok(StoredPrice {
                    price_cents: row.get(0)?,
                    last_alerted_cents: row.get(1)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;

    match existing {
        None => {
            conn.execute(
                "INSERT INTO prices(sku, price_cents, last_alerted_cents) VALUES(?1, ?2, -1)",
                params![item.sku, item.price_cents],
            )
            .map_err(|e| e.to_string())?;
            Ok(0)
        }
        Some(prev) => {
            let dropped = prev.price_cents > 0
                && item.price_cents.saturating_mul(100) <= prev.price_cents.saturating_mul(85)
                && item.price_cents != prev.last_alerted_cents;

            if dropped {
                let alert = DropAlert {
                    sku: &item.sku,
                    old_cents: prev.price_cents,
                    new_cents: item.price_cents,
                };
                let payload = serde_json::to_string(&alert).map_err(|e| e.to_string())?;
                post_alert(webhook_url, &payload)?;
                conn.execute(
                    "UPDATE prices SET price_cents = ?1, last_alerted_cents = ?1 WHERE sku = ?2",
                    params![item.price_cents, item.sku],
                )
                .map_err(|e| e.to_string())?;
                Ok(1)
            } else {
                conn.execute(
                    "UPDATE prices SET price_cents = ?1 WHERE sku = ?2",
                    params![item.price_cents, item.sku],
                )
                .map_err(|e| e.to_string())?;
                Ok(0)
            }
        }
    }
}

pub fn poll_price_drops(
    conn: &Connection,
    store_a: String,
    store_b: String,
    webhook_url: &str,
) -> Result<i64, String> {
    let h_a = thread::spawn(move || fetch_store_feed(&store_a));
    let h_b = thread::spawn(move || fetch_store_feed(&store_b));

    let res_a = h_a.join().map_err(|_| "thread_a_panic".to_string())?;
    let res_b = h_b.join().map_err(|_| "thread_b_panic".to_string())?;

    let client = reqwest::blocking::Client::new();
    let post = |url: &str, body: &str| -> Result<(), String> {
        let r = client
            .post(url)
            .body(body.to_string())
            .send()
            .map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("webhook_http_{}", r.status().as_u16()));
        }
        Ok(())
    };

    let mut alerts = 0i64;
    let mut ok_stores = 0i64;

    match res_a {
        Ok(items) => {
            ok_stores += 1;
            for item in &items {
                alerts += process_price_item(conn, item, webhook_url, &post)?;
            }
        }
        Err(e) => eprintln!("WARN: store_a failed: {e}"),
    }

    match res_b {
        Ok(items) => {
            ok_stores += 1;
            for item in &items {
                alerts += process_price_item(conn, item, webhook_url, &post)?;
            }
        }
        Err(e) => eprintln!("WARN: store_b failed: {e}"),
    }

    if ok_stores == 0 {
        return Err("all_store_feeds_failed".to_string());
    }
    Ok(alerts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_price_drop_threshold() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE prices(sku TEXT PRIMARY KEY, price_cents INTEGER, last_alerted_cents INTEGER)",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO prices VALUES('SKU1', 1000, -1), ('SKU2', 1000, -1)", [])
            .unwrap();
        let mock_post = |_: &str, _: &str| Ok(());
        let a = process_price_item(&conn, &PriceItem { sku: "SKU1".into(), price_cents: 850 }, "https://hooks.example/alerts", &mock_post).unwrap();
        assert_eq!(a, 1);
        let b = process_price_item(&conn, &PriceItem { sku: "SKU2".into(), price_cents: 900 }, "https://hooks.example/alerts", &mock_post).unwrap();
        assert_eq!(b, 0);
    }
}
