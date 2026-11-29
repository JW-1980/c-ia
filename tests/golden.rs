//! Integration tests: run cia check against all golden fixtures.
//!
//! Each fixture is a .cia file in tests/golden/ with a matching
//! .expected file containing the exact diagnostic output.
//! When the compiler is implemented, enable this test with:
//!   cargo test --test golden -- --nocapture

#[test]
fn golden_fixtures_exist() {
    let dir = std::path::Path::new("tests/golden");
    assert!(dir.exists(), "tests/golden/ directory must exist");
    let entries = std::fs::read_dir(dir).expect("read tests/golden/");
    let count = entries.count();
    assert_eq!(count, 40, "expected 40 golden fixtures, found {}", count);
}
