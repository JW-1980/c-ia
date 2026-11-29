use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct SessionClaims {
    pub user_id: String,
    pub tenant_id: String,
    pub role: String,
}

#[derive(Debug, Clone)]
pub struct VerifiedSession(SessionClaims);

impl VerifiedSession {
    pub fn claims(&self) -> &SessionClaims {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantInvoice {
    pub id: i64,
    pub tenant_id: String,
    pub amount_cents: i64,
}

fn is_valid_token_shape(token: &str) -> bool {
    (16..=512).contains(&token.len())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

pub fn mint_session_proof(
    raw_token: &str,
    verify_jwt: &dyn Fn(&str, &str) -> Result<String, String>,
) -> Result<VerifiedSession, String> {
    if !is_valid_token_shape(raw_token) {
        return Err("unauthorized".to_string());
    }
    let secret = env::var("AUTH_HMAC_KEY").map_err(|_| "unauthorized".to_string())?;
    let payload = verify_jwt(raw_token, &secret).map_err(|_| "unauthorized".to_string())?;
    let claims: SessionClaims =
        serde_json::from_str(&payload).map_err(|_| "unauthorized".to_string())?;
    Ok(VerifiedSession(claims))
}

pub fn read_authorized_invoice(
    conn: &Connection,
    session: &VerifiedSession,
    invoice_id: i64,
) -> Result<TenantInvoice, String> {
    let invoice: Option<TenantInvoice> = conn
        .query_row(
            "SELECT id, tenant_id, amount_cents FROM invoices WHERE id = ?1",
            params![invoice_id],
            |row| {
                Ok(TenantInvoice {
                    id: row.get(0)?,
                    tenant_id: row.get(1)?,
                    amount_cents: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(|e| e.to_string())?;

    let inv = invoice.ok_or_else(|| "not_found".to_string())?;
    let claims = session.claims();
    if claims.role == "ADMIN" || claims.tenant_id == inv.tenant_id {
        Ok(inv)
    } else {
        Err("forbidden".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_cross_tenant_idor_blocked() {
        env::set_var("AUTH_HMAC_KEY", "test_secret_key_never_logged");
        let conn = Connection::open_in_memory().unwrap();
        conn.execute(
            "CREATE TABLE invoices(id INTEGER PRIMARY KEY, tenant_id TEXT, amount_cents INTEGER)",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO invoices VALUES(99, 'tenant_b', 5000)", [])
            .unwrap();
        let mock_verify = |_: &str, _: &str| {
            Ok(r#"{"user_id":"u1","tenant_id":"tenant_a","role":"USER"}"#.to_string())
        };
        let sess = mint_session_proof("hdr.payload_token_123456.sig", &mock_verify).unwrap();
        let res = read_authorized_invoice(&conn, &sess, 99);
        assert_eq!(res.unwrap_err(), "forbidden");
    }
}
