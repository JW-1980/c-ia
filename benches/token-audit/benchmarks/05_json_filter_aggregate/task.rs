use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct OrderLine {
    pub amount_cents: i64,
    pub currency: String,
    pub country: String,
}

pub fn aggregate_taxed_orders(
    raw_json: &str,
    target_currency: &str,
    min_cents: i64,
    calc_vat_inclusive: &dyn Fn(i64, &str) -> i64,
) -> Result<i64, String> {
    let lines: Vec<OrderLine> = serde_json::from_str(raw_json).map_err(|e| e.to_string())?;
    let mut total: i64 = 0;

    for line in &lines {
        if line.amount_cents < 0 {
            return Err("negative_amount".to_string());
        }
        if line.currency == target_currency && line.amount_cents >= min_cents {
            let taxed = calc_vat_inclusive(line.amount_cents, &line.country);
            total = total
                .checked_add(taxed)
                .ok_or_else(|| "overflow".to_string())?;
        }
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_order_aggregation_and_negative_guard() {
        let mock_vat = |amount: i64, _: &str| amount + (amount * 21) / 100;
        let payload = r#"[{"amount_cents":1000,"currency":"EUR","country":"NL"},{"amount_cents":200,"currency":"EUR","country":"NL"},{"amount_cents":1500,"currency":"USD","country":"US"}]"#;
        let total = aggregate_taxed_orders(payload, "EUR", 500, &mock_vat).unwrap();
        assert_eq!(total, 1210);

        let neg = r#"[{"amount_cents":-5,"currency":"EUR","country":"NL"}]"#;
        assert_eq!(
            aggregate_taxed_orders(neg, "EUR", 500, &mock_vat).unwrap_err(),
            "negative_amount"
        );
    }
}
