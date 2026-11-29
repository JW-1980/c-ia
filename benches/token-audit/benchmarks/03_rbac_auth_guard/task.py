from dataclasses import dataclass
import json
import os
import re
import sqlite3
from typing import Callable

TOKEN_RE = re.compile(r"^[A-Za-z0-9._-]{16,512}$")


@dataclass(frozen=True)
class SessionClaims:
    user_id: str
    tenant_id: str
    role: str


@dataclass(frozen=True)
class TenantInvoice:
    id: int
    tenant_id: str
    amount_cents: int


def mint_session_proof(
    raw_token: str, verify_jwt: Callable[[str, str], str]
) -> SessionClaims:
    if not TOKEN_RE.match(raw_token):
        raise PermissionError("unauthorized")
    secret = os.environ.get("AUTH_HMAC_KEY")
    if not secret:
        raise PermissionError("unauthorized")
    try:
        payload = verify_jwt(raw_token, secret)
        data = json.loads(payload)
        return SessionClaims(
            user_id=str(data["user_id"]),
            tenant_id=str(data["tenant_id"]),
            role=str(data["role"]),
        )
    except Exception as exc:
        raise PermissionError("unauthorized") from exc


def read_authorized_invoice(
    conn: sqlite3.Connection, session: SessionClaims, invoice_id: int
) -> TenantInvoice:
    row = conn.execute(
        "SELECT id, tenant_id, amount_cents FROM invoices WHERE id = ?",
        (invoice_id,),
    ).fetchone()
    if row is None:
        raise KeyError("not_found")
    inv = TenantInvoice(id=int(row[0]), tenant_id=str(row[1]), amount_cents=int(row[2]))
    if session.role == "ADMIN" or session.tenant_id == inv.tenant_id:
        return inv
    raise PermissionError("forbidden")


def test_verify_cross_tenant_idor_blocked() -> None:
    os.environ["AUTH_HMAC_KEY"] = "test_secret_key_never_logged"
    conn = sqlite3.connect(":memory:")
    conn.execute("CREATE TABLE invoices(id INTEGER PRIMARY KEY, tenant_id TEXT, amount_cents INTEGER)")
    conn.execute("INSERT INTO invoices VALUES(99, 'tenant_b', 5000)")
    sess = mint_session_proof(
        "hdr.payload_token_123456.sig",
        lambda tok, sec: '{"user_id":"u1","tenant_id":"tenant_a","role":"USER"}',
    )
    try:
        read_authorized_invoice(conn, sess, 99)
        assert False, "expected forbidden"
    except PermissionError as exc:
        assert str(exc) == "forbidden"
