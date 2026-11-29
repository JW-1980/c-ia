// Measures arbitrary text fragments against every available encoding.
// Input: one `key<US>text` record per line (text must not contain a newline).
// Output: `key<US>count_for_each_encoding` then `<US>mean`.
use std::io::{self, BufRead};

fn main() {
    let names: Vec<String> = tiktoken::list_encodings()
        .into_iter()
        .map(|s| s.to_string())
        .collect();
    let encs: Vec<_> = names
        .iter()
        .map(|n| tiktoken::get_encoding(n).expect("encoding"))
        .collect();
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.is_empty() {
            continue;
        }
        let mut it = line.splitn(2, '\u{1f}');
        let key = it.next().unwrap_or("");
        let text = it.next().unwrap_or("");
        let mut counts = Vec::new();
        for e in &encs {
            counts.push(e.encode(text).len());
        }
        let mean = counts.iter().sum::<usize>() as f64 / counts.len() as f64;
        let joined: Vec<String> = counts.iter().map(|c| c.to_string()).collect();
        println!("{}\u{1f}{}\u{1f}{:.4}", key, joined.join(","), mean);
    }
}
