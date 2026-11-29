// Task 07 — Resumable Paginated Sync. Ported from task.cia.
//
// The transport and store are traits so the task stays dependency-free while
// keeping the same contract: cursor persistence, dedupe by id, one retry, and no
// partial write on a second failure.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub items: Vec<Item>,
    pub next: String, // empty = last page
}

pub trait Fetcher {
    fn get(&mut self, url: &str) -> Result<Page, String>;
}

pub trait Store {
    fn cursor(&self, name: &str) -> Option<String>;
    fn insert_missing(&mut self, items: &[Item]) -> i64;
    fn set_cursor(&mut self, name: &str, cursor: &str);
    fn set_error(&mut self, name: &str, err: &str);
}

fn fetch_page(f: &mut dyn Fetcher, url: &str) -> Result<Page, String> {
    match f.get(url) {
        Ok(p) => Ok(p),
        Err(_) => {
            std::thread::sleep(std::time::Duration::from_millis(1));
            f.get(url)
        }
    }
}

/// Returns the number of newly inserted rows. The cursor is persisted before the
/// next page is fetched, so a crash re-fetches at most one page.
pub fn sync(store: &mut dyn Store, fetcher: &mut dyn Fetcher, name: &str, seed: &str) -> Result<i64, String> {
    let mut cursor = store.cursor(name).unwrap_or_else(|| seed.to_string());
    let mut inserted = 0i64;
    loop {
        let page = match fetch_page(fetcher, &cursor) {
            Ok(p) => p,
            Err(e) => {
                store.set_error(name, &e);
                return Err(e);
            }
        };
        inserted += store.insert_missing(&page.items);
        if page.next.is_empty() {
            store.set_cursor(name, "");
            return Ok(inserted);
        }
        store.set_cursor(name, &page.next);
        cursor = page.next;
    }
}

fn item(id: i64) -> Item {
    Item { id, name: format!("n{}", id) }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct InMemory {
        rows: HashMap<i64, String>,
        cursor: HashMap<String, String>,
        errors: HashMap<String, String>,
    }

    impl Store for InMemory {
        fn cursor(&self, name: &str) -> Option<String> {
            self.cursor.get(name).filter(|c| !c.is_empty()).cloned()
        }
        fn insert_missing(&mut self, items: &[Item]) -> i64 {
            let mut n = 0;
            for it in items {
                if self.rows.insert(it.id, it.name.clone()).is_none() {
                    n += 1;
                }
            }
            n
        }
        fn set_cursor(&mut self, name: &str, cursor: &str) {
            self.cursor.insert(name.to_string(), cursor.to_string());
        }
        fn set_error(&mut self, name: &str, err: &str) {
            self.errors.insert(name.to_string(), err.to_string());
        }
    }

    struct Fake {
        pages: HashMap<String, Page>,
        fail_once: Option<String>,
        calls: usize,
    }

    impl Fetcher for Fake {
        fn get(&mut self, url: &str) -> Result<Page, String> {
            self.calls += 1;
            if let Some(u) = &self.fail_once {
                if u == url {
                    self.fail_once = None;
                    return Err("timeout".into());
                }
            }
            self.pages.get(url).cloned().ok_or_else(|| "404".to_string())
        }
    }

    fn store() -> InMemory {
        InMemory { rows: HashMap::new(), cursor: HashMap::new(), errors: HashMap::new() }
    }

    fn fake(pages: Vec<(&str, Page)>, fail_once: Option<&str>) -> Fake {
        Fake {
            pages: pages.into_iter().map(|(u, p)| (u.to_string(), p)).collect(),
            fail_once: fail_once.map(|s| s.to_string()),
            calls: 0,
        }
    }

    #[test]
    fn page_with_three_items_inserts_three() {
        let mut s = store();
        let mut f = fake(vec![("p1", Page { items: vec![item(1), item(2), item(3)], next: String::new() })], None);
        assert_eq!(sync(&mut s, &mut f, "main", "p1").unwrap(), 3);
    }

    #[test]
    fn resume_does_not_duplicate() {
        let mut s = store();
        s.rows.insert(1, "n1".into());
        s.rows.insert(2, "n2".into());
        let mut f = fake(vec![("p2", Page { items: vec![item(1), item(2), item(3)], next: String::new() })], None);
        s.set_cursor("main", "p2");
        assert_eq!(sync(&mut s, &mut f, "main", "p1").unwrap(), 1);
    }

    #[test]
    fn one_failure_is_retried() {
        let mut s = store();
        let mut f = fake(vec![("p1", Page { items: vec![item(1)], next: String::new() })], Some("p1"));
        assert_eq!(sync(&mut s, &mut f, "main", "p1").unwrap(), 1);
        assert_eq!(f.calls, 2);
    }

    #[test]
    fn two_failures_return_err_and_keep_the_cursor() {
        let mut s = store();
        struct AlwaysFail;
        impl Fetcher for AlwaysFail {
            fn get(&mut self, _u: &str) -> Result<Page, String> {
                Err("down".into())
            }
        }
        s.set_cursor("main", "p1");
        assert_eq!(sync(&mut s, &mut AlwaysFail, "main", "p0").unwrap_err(), "down");
        assert_eq!(s.cursor.get("main").unwrap(), "p1");
    }
}

fn main() {
    // Acceptance run: one page, resumed, deduplicated.
    struct S {
        rows: HashMap<i64, String>,
        cursor: HashMap<String, String>,
        errors: HashMap<String, String>,
    }
    impl Store for S {
        fn cursor(&self, name: &str) -> Option<String> {
            self.cursor.get(name).filter(|c| !c.is_empty()).cloned()
        }
        fn insert_missing(&mut self, items: &[Item]) -> i64 {
            let mut n = 0;
            for it in items {
                if self.rows.insert(it.id, it.name.clone()).is_none() {
                    n += 1;
                }
            }
            n
        }
        fn set_cursor(&mut self, name: &str, c: &str) {
            self.cursor.insert(name.into(), c.into());
        }
        fn set_error(&mut self, name: &str, e: &str) {
            self.errors.insert(name.into(), e.into());
        }
    }
    struct F;
    impl Fetcher for F {
        fn get(&mut self, _u: &str) -> Result<Page, String> {
            Ok(Page { items: vec![item(1), item(2), item(3)], next: String::new() })
        }
    }
    let mut s = S { rows: HashMap::new(), cursor: HashMap::new(), errors: HashMap::new() };
    let mut f = F;
    let n = sync(&mut s, &mut f, "main", "p1").expect("sync");
    assert_eq!(n, 3);
    let again = sync(&mut s, &mut f, "main", "p1").expect("sync");
    assert_eq!(again, 0, "second run must insert nothing");
    println!("ok inserted={} rerun={}", n, again);
}
