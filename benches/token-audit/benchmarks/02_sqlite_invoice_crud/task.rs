use rusqlite::{params, Connection, OptionalExtension};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub id: i64,
    pub customer_id: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
}

fn is_valid_customer_id(s: &str) -> bool {
    (3..=32).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub fn create_invoice(
    conn: &Connection,
    raw_customer_id: &str,
    amount_cents: i64,
    raw_currency: &str,
) -> Result<Invoice, String> {
    if !is_valid_customer_id(raw_customer_id) {
        return Err("invalid_customer_id".to_string());
    }
    if raw_currency != "EUR" && raw_currency != "USD" {
        return Err("invalid_currency".to_string());
    }
    if amount_cents <= 0 {
        return Err("invalid_amount".to_string());
    }

    let id: i64 = conn
        .query_row(
            "INSERT INTO invoices(customer_id, amount_cents, currency, status) VALUES(?1, ?2, ?3, 'OPEN') RETURNING id",
            params![raw_customer_id, amount_cents, raw_currency],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    Ok(Invoice {
        id,
        customer_id: raw_customer_id.to_string(),
        amount_cents,
        currency: raw_currency.to_string(),
        status: "OPEN".to_string(),
    })
}

pub fn mark_invoice_paid(conn: &Connection, invoice_id: i64) -> Result<Invoice, String> {
    let existing: Option<Invoice> = conn
        .query_row(
            "SELECT id, customer_id, amount_cents, currency, status FROM invoices WHERE id = ?1",
            params![invoice_id],
            |row| {
                Ok(Invoice {
                    id: row.get(0)?,
                    customer_id: row.get(1)?,
                    amount_cents: row.get(2)?,
                    currency: row.get(3)?,
                    status: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;

    let mut inv = existing.ok_or_else(|| "not_found".to_string())?;
    if inv.status == "PAID" {
        return Err("already_paid".to_string());
    }

    conn.execute(
        "UPDATE invoices SET status = 'PAID' WHERE id = ?1",
        params![invoice_id],
    )
    .map_err(|e| e.to_string())?;

    inv.status = "PAID".to_string();
    Ok(inv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_invoice_crud_and_validation() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE invoices(id INTEGER PRIMARY KEY AUTOINCREMENT, customer_id TEXT, amount_cents INTEGER, currency TEXT, status TEXT)",
            [],
        )
        .unwrap();
        assert!(create_invoice(&conn, "CUST_01", 4500, "GBP").is_err());
        let created = create_invoice(&conn, "CUST_01", 4500, "EUR").unwrap();
        let paid = mark_invoice_paid(&conn, created.id).unwrap();
        assert_eq!(paid.status, "PAID");
    }
}
