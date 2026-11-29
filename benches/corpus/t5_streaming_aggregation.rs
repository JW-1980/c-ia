// Rust — Benchmark Corpus: T5 Streaming aggregation
// Task: Read a 10 MB JSONL file line-by-line, compute a running sum, write to CSV.

use std::io::{BufRead, BufReader, Write};
use serde::Deserialize;
use anyhow::Result;

#[derive(Debug, Deserialize)]
struct Row {
    key: String,
    value: f64,
}

fn aggregate_jsonl(input_path: &str, output_path: &str) -> Result<f64> {
    let file = std::fs::File::open(input_path)?;
    let reader = BufReader::new(file);
    let mut total: f64 = 0.0;

    for line in reader.lines() {
        let line = line?;
        let row: Row = serde_json::from_str(&line)?;
        total += row.value;
    }

    let mut out = std::fs::File::create(output_path)?;
    write!(out, "total,{}\n", total)?;
    Ok(total)
}
