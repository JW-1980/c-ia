// Task 06 — Cost Ledger. Ported from task.cia.
//
// Money is integer micro-USD; tokens are i64. No f64 anywhere: the point of the
// task is that a measurement pipeline can be exactly reproducible.

#[derive(Debug, Clone)]
pub struct Usage {
    pub model: String,
    pub input: i64,
    pub cache_write: i64,
    pub cache_read: i64,
    pub output: i64,
    pub verified: bool,
}

#[derive(Debug, Clone)]
pub struct Price {
    pub model: String,
    pub input: i64,
    pub cache_write: i64,
    pub cache_read: i64,
    pub output: i64,
}

/// Price one usage row in micro-USD, rejecting impossible token buckets.
pub fn cost_usage(usage: &Usage, price: &Price) -> Result<i64, String> {
    if usage.cache_write + usage.cache_read > usage.input {
        return Err("bad_usage".into());
    }
    if usage.input < 0 || usage.output < 0 || usage.cache_write < 0 || usage.cache_read < 0 {
        return Err("bad_usage".into());
    }
    let micros = usage.input * price.input
        + usage.cache_write * price.cache_write
        + usage.cache_read * price.cache_read
        + usage.output * price.output;
    Ok(micros / 1_000_000)
}

/// A missing price row is unpriceable, never free.
pub fn find_price<'a>(prices: &'a [Price], model: &str) -> Option<&'a Price> {
    prices.iter().find(|p| p.model == model)
}

pub fn cost_batch(usages: &[Usage], prices: &[Price]) -> Result<Vec<i64>, String> {
    let mut out = Vec::with_capacity(usages.len());
    for u in usages {
        let p = find_price(prices, &u.model).ok_or("unpriced_model")?;
        out.push(cost_usage(u, p)?);
    }
    Ok(out)
}

/// Total micro-USD divided by verified passes; no passes is an error.
pub fn cost_per_pass(usages: &[Usage], prices: &[Price]) -> Result<i64, String> {
    let costs = cost_batch(usages, prices)?;
    let total: i64 = costs.iter().sum();
    let passes = usages.iter().filter(|u| u.verified).count() as i64;
    if passes == 0 {
        return Err("no_passing_tasks".into());
    }
    Ok(total / passes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(model: &str, verified: bool) -> Usage {
        Usage {
            model: model.into(),
            input: 1000,
            cache_write: 0,
            cache_read: 0,
            output: 500,
            verified,
        }
    }

    fn price(model: &str) -> Price {
        Price {
            model: model.into(),
            input: 2_000_000,
            cache_write: 2_500_000,
            cache_read: 100_000,
            output: 10_000_000,
        }
    }

    #[test]
    fn prices_a_row() {
        let c = cost_usage(&usage("m", true), &price("m")).unwrap();
        assert_eq!(c, 7000); // 1000*2e6 + 500*10e6 = 7e9 micro / 1e6
    }

    #[test]
    fn divides_by_passes() {
        let us = vec![usage("m", true), usage("m", false)];
        let ps = vec![price("m")];
        assert_eq!(cost_per_pass(&us, &ps).unwrap(), 14_000);
    }

    #[test]
    fn rejects_impossible_buckets() {
        let mut u = usage("m", true);
        u.cache_read = 4000; // more cached than input
        assert!(cost_usage(&u, &price("m")).is_err());
    }

    #[test]
    fn unpriced_model_is_an_error() {
        let us = vec![usage("other", true)];
        let ps = vec![price("m")];
        assert_eq!(cost_batch(&us, &ps).unwrap_err(), "unpriced_model");
    }

    #[test]
    fn zero_passes_is_an_error() {
        let us = vec![usage("m", false)];
        let ps = vec![price("m")];
        assert_eq!(cost_per_pass(&us, &ps).unwrap_err(), "no_passing_tasks");
    }
}

fn main() {
    // Self-check, so `rustc task.rs && ./task` is the acceptance run.
    let u = Usage { model: "m".into(), input: 1000, cache_write: 0, cache_read: 0, output: 500, verified: true };
    let p = Price { model: "m".into(), input: 2_000_000, cache_write: 2_500_000, cache_read: 100_000, output: 10_000_000 };
    let one = cost_usage(&u, &p).expect("cost");
    let per = cost_per_pass(&[u.clone(), Usage { verified: false, ..u }], std::slice::from_ref(&p)).expect("per pass");
    assert_eq!(one, 7000);
    assert_eq!(per, 14_000);
    println!("ok cost_usage={} cost_per_pass={}", one, per);
}
