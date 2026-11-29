//! Integration tests: run the benchmark corpus through tokenizers.
//!
//! When implemented, each corpus file is tokenized under o200k, cl100k,
//! Qwen, and DeepSeek tokenizers. Results are compared against the
//! per-language baselines documented in §29.
//!
//! Run with: cargo test --test corpus -- --nocapture

#[test]
fn corpus_files_exist() {
    let corpus = [
        "benches/corpus/t1_http_json_filter.cia",
        "benches/corpus/t1_http_json_filter.rs",
        "benches/corpus/t1_http_json_filter.py",
        "benches/corpus/t2_sqlite_crud.cia",
        "benches/corpus/t2_sqlite_crud.rs",
        "benches/corpus/t2_sqlite_crud.py",
        "benches/corpus/t3_retry_state_machine.cia",
        "benches/corpus/t3_retry_state_machine.rs",
        "benches/corpus/t3_retry_state_machine.py",
        "benches/corpus/t4_auth_pagination.cia",
        "benches/corpus/t4_auth_pagination.rs",
        "benches/corpus/t4_auth_pagination.py",
        "benches/corpus/t5_streaming_aggregation.cia",
        "benches/corpus/t5_streaming_aggregation.rs",
        "benches/corpus/t5_streaming_aggregation.py",
    ];
    for path in &corpus {
        assert!(std::path::Path::new(path).exists(), "missing corpus file: {}", path);
    }
}
