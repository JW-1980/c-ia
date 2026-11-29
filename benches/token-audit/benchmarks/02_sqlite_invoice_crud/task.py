from dataclasses import dataclass
import re
import sqlite3

CUSTOMER_ID_RE = re.compile(r"^[A-Z0-9_-]{3,32}$")
VALID_CURRENCIES = {"EUR", "USD"}


@dataclass(frozen=True)
class Invoice:
    id: int
    customer_id: str
    amount_cents: int
    currency: str
    status: str


def create_invoice(
    conn: sqlite3.Connection, raw_customer_id: str, amount_cents: int, raw_currency: str
) -> Invoice:
    if not CUSTOMER_ID_RE.match(raw_customer_id):
        raise ValueError("invalid_customer_id")
    if raw_currency not in VALID_CURRENCIES:
        raise ValueError("invalid_currency")
    if amount_cents <= 0:
        raise ValueError("invalid_amount")

    cur = conn.execute(
        "INSERT INTO invoices(customer_id, amount_cents, currency, status) VALUES(?, ?, ?, 'OPEN') RETURNING id",
        (raw_customer_id, amount_cents, raw_currency),
    )
    row = cur.fetchone()
    conn.commit()
    return Invoice(
        id=int(row[0]),
        customer_id=raw_customer_id,
        amount_cents=amount_cents,
        currency=raw_currency,
        status="OPEN",
    )


def mark_invoice_paid(conn: sqlite3.Connection, invoice_id: int) -> Invoice:
    row = conn.execute(
        "SELECT id, customer_id, amount_cents, currency, status FROM invoices WHERE id = ?",
        (invoice_id,),
    ).fetchone()
    if row is None:
        raise KeyError("not_found")
    if row[4] == "PAID":
        raise ValueError("already_paid")

    conn.execute("UPDATE invoices SET status = 'PAID' WHERE id = ?", (invoice_id,))
    conn.commit()
    return Invoice(
        id=int(row[0]),
        customer_id=str(row[1]),
        amount_cents=int(row[2]),
        currency=str(row[3]),
        status="PAID",
    )


def test_verify_invoice_crud_and_validation() -> None:
    conn = sqlite3.connect(":memory:")
    conn.execute(
        "CREATE TABLE invoices(id INTEGER PRIMARY KEY AUTOINCREMENT, customer_id TEXT, amount_cents INTEGER, currency TEXT, status TEXT)"
    )
    try:
        create_invoice(conn, "CUST_01", 4500, "GBP")
        assert False, "expected ValueError"
    except ValueError:
        pass
    inv = create_invoice(conn, "CUST_01", 4500, "EUR")
    paid = mark_invoice_paid(conn, inv.id)
    assert paid.status == "PAID"
