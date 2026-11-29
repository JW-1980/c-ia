// Rust — Benchmark Corpus: T2 SQLite CRUD
// Task: Insert N records, query with parameterized filter, update one, delete by ID, report counts.

use rusqlite::Connection;
use anyhow::Result;

fn crud_workflow(db_path: &str, filter_label: &str) -> Result<(i64, i64, i64)> {
    let conn = Connection::open(db_path)?;
    conn.execute("INSERT INTO records (label, value) VALUES ('alpha', 10), ('beta', 20), ('gamma', 30)", [])?;
    let inserted = conn.last_insert_rowid() as i64;
    let mut stmt = conn.prepare("SELECT id, label, value FROM records WHERE label=$1")?;
    let rows: Vec<_> = stmt.query_map([filter_label], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    })?.collect::<Result<_, _>>()?;
    let queried = rows.len() as i64;
    conn.execute("UPDATE records SET value=99 WHERE id=$1", &[rows[0].0])?;
    conn.execute("DELETE FROM records WHERE id=$1", &[rows[0].0])?;
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM records", [], |r| r.get(0))?;
    Ok((inserted, queried, total))
}
