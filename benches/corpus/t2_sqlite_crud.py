# Python — Benchmark Corpus: T2 SQLite CRUD
# Task: Insert N records, query with parameterized filter, update one, delete by ID, report counts.

import sqlite3

def crud_workflow(db_path: str, filter_label: str) -> tuple[int, int, int]:
    conn = sqlite3.connect(db_path)
    cur = conn.cursor()
    cur.execute("INSERT INTO records (label, value) VALUES ('alpha', 10), ('beta', 20), ('gamma', 30)")
    inserted = cur.lastrowid
    cur.execute("SELECT id, label, value FROM records WHERE label=?", (filter_label,))
    rows = cur.fetchall()
    queried = len(rows)
    cur.execute("UPDATE records SET value=99 WHERE id=?", (rows[0][0],))
    cur.execute("DELETE FROM records WHERE id=?", (rows[0][0],))
    cur.execute("SELECT COUNT(*) FROM records")
    total = cur.fetchone()[0]
    conn.commit()
    return inserted, queried, total
