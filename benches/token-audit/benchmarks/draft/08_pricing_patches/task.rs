// Task 08 — Pricing Pipeline. Ported from task.cia.
//
// Base tiering, then the two change requests the benchmark scores:
// CR1 adds the `partner` tier, CR2 adds the per-tenant cap.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Quote {
    pub sku: String,
    pub qty: i64,
    pub unit: i64,
    pub tenant: String,
}

pub trait Rates {
    fn pct(&self, tier: &str) -> Option<i64>;
    fn cap(&self, tenant: &str) -> Option<i64>;
}

pub fn tier(qty: i64) -> &'static str {
    if qty < 10 {
        "small"
    } else if qty < 100 {
        "bulk"
    } else {
        "partner"
    }
}

/// unit*qty less the tier discount, rounded half-up to a whole cent, capped per
/// tenant. Integer arithmetic only — no f64 touches money.
pub fn price(q: &Quote, rates: &dyn Rates) -> Result<i64, String> {
    if q.qty <= 0 {
        return Err("bad_qty".into());
    }
    let pct = rates.pct(tier(q.qty)).ok_or("unknown_tier")?;
    let gross = q.unit * q.qty;
    let discount = (gross * pct + 50) / 100;
    let net = gross - discount;
    let cap = rates.cap(&q.tenant).ok_or("missing_tenant_cap")?;
    Ok(net.min(cap))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Table {
        pct: HashMap<String, i64>,
        cap: HashMap<String, i64>,
    }
    impl Rates for Table {
        fn pct(&self, tier: &str) -> Option<i64> {
            self.pct.get(tier).copied()
        }
        fn cap(&self, tenant: &str) -> Option<i64> {
            self.cap.get(tenant).copied()
        }
    }

    fn table() -> Table {
        let mut pct = HashMap::new();
        pct.insert("small".to_string(), 0);
        pct.insert("bulk".to_string(), 5);
        pct.insert("partner".to_string(), 10);
        let mut cap = HashMap::new();
        cap.insert("t1".to_string(), 100_000);
        Table { pct, cap }
    }

    fn q(qty: i64) -> Quote {
        Quote { sku: "S".into(), qty, unit: 100, tenant: "t1".into() }
    }

    #[test]
    fn cr1_partner_tier_exists() {
        assert_eq!(price(&q(100), &table()).unwrap(), 9000); // 10000 - 10%
        assert_eq!(price(&q(10), &table()).unwrap(), 950); // 1000 - 5%
        assert_eq!(price(&q(9), &table()).unwrap(), 900); // no discount
    }

    #[test]
    fn cr2_cap_applies() {
        let mut t = table();
        t.cap.insert("t1".to_string(), 5000);
        assert_eq!(price(&q(100), &t).unwrap(), 5000);
    }

    #[test]
    fn bad_input_is_an_error() {
        assert_eq!(price(&q(0), &table()).unwrap_err(), "bad_qty");
        let mut t = table();
        t.cap.clear();
        assert_eq!(price(&q(10), &t).unwrap_err(), "missing_tenant_cap");
        let mut t2 = table();
        t2.pct.clear();
        assert_eq!(price(&q(10), &t2).unwrap_err(), "unknown_tier");
    }

    #[test]
    fn rounding_is_half_up() {
        // 3 units at 10 cents, 5% discount = 30 - 1.5 => 1.5 rounds to 2.
        let t = table();
        let quote = Quote { sku: "S".into(), qty: 10, unit: 3, tenant: "t1".into() };
        assert_eq!(price(&quote, &t).unwrap(), 28); // 30 - round(1.5)
    }
}

fn main() {
    struct T {
        pct: HashMap<String, i64>,
        cap: HashMap<String, i64>,
    }
    impl Rates for T {
        fn pct(&self, tier: &str) -> Option<i64> {
            self.pct.get(tier).copied()
        }
        fn cap(&self, tenant: &str) -> Option<i64> {
            self.cap.get(tenant).copied()
        }
    }
    let mut pct = HashMap::new();
    pct.insert("partner".to_string(), 10);
    let mut cap = HashMap::new();
    cap.insert("t1".to_string(), 5000);
    let t = T { pct, cap };
    let q = Quote { sku: "S".into(), qty: 100, unit: 100, tenant: "t1".into() };
    let got = price(&q, &t).expect("price");
    assert_eq!(got, 5000);
    println!("ok partner_capped={}", got);
}
