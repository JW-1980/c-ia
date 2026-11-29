# Python — Benchmark Corpus: T5 Streaming aggregation
# Task: Read a 10 MB JSONL file line-by-line, compute a running sum, write to CSV.

import json
import csv

def aggregate_jsonl(input_path: str, output_path: str) -> float:
    total = 0.0
    with open(input_path, "r") as f:
        for line in f:
            row = json.loads(line)
            total += row["value"]
    with open(output_path, "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["total", total])
    return total
