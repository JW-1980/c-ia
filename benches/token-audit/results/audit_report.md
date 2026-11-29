# CIA Step 1 — Empirical Tokenizer Audit Report

> **Status:** EXECUTED via Rust `tiktoken` v5 (offline embedded vocabularies)  
> **Encodings Audited (8):** `o200k_base`, `cl100k_base`, `deepseek_v4`, `kimi_k3`, `glm5`, `qwen3_5`, `llama4`, `mistral_v15`  
> **Caveat:** Anthropic Claude and Google Gemini do not publish `tiktoken`-compatible offline vocabularies; `o200k_base` is only a proxy for those providers.

## 1A. Atomic Syntax & Opcode BPE Split Audit

Flags any CIA v0.1 construct that splits into `> 1` BPE token across modern vocabularies.

| Category | Atom | o200k_base | cl100k_base | deepseek_v4 | kimi_k3 | glm5 | qwen3_5 | llama4 | mistral_v15 | Avg | o200k_base Split |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| `pure_op` | `add` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["add"]` |
| `pure_op` | `sub` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["sub"]` |
| `pure_op` | `mul` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["mul"]` |
| `pure_op` | `div` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["div"]` |
| `pure_op` | `mod` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["mod"]` |
| `pure_op` | `add.chk` | 2 | 2 | 3 | 2 | 2 | 2 | 2 | 3 | **2.25** | `["add", ".chk"]` |
| `pure_op` | `eq` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["eq"]` |
| `pure_op` | `ne` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["ne"]` |
| `pure_op` | `lt` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["lt"]` |
| `pure_op` | `le` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["le"]` |
| `pure_op` | `gt` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["gt"]` |
| `pure_op` | `ge` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["ge"]` |
| `pure_op` | `and` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["and"]` |
| `pure_op` | `or` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["or"]` |
| `pure_op` | `xor` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["xor"]` |
| `pure_op` | `not` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["not"]` |
| `pure_op` | `ok` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["ok"]` |
| `pure_op` | `err` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["err"]` |
| `pure_op` | `some` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["some"]` |
| `pure_op` | `none` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["none"]` |
| `pure_op` | `is_err` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["is", "_err"]` |
| `pure_op` | `len` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["len"]` |
| `pure_op` | `field` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["field"]` |
| `pure_op` | `new` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["new"]` |
| `stdlib_op` | `arr.new` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["arr", ".new"]` |
| `stdlib_op` | `arr.push` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["arr", ".push"]` |
| `stdlib_op` | `arr.get` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["arr", ".get"]` |
| `stdlib_op` | `map.new` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["map", ".new"]` |
| `stdlib_op` | `map.get` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["map", ".get"]` |
| `stdlib_op` | `map.set` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["map", ".set"]` |
| `stdlib_op` | `json.parse` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["json", ".parse"]` |
| `stdlib_op` | `json.dump` | 2 | 2 | 3 | 2 | 2 | 2 | 2 | 2 | **2.12** | `["json", ".dump"]` |
| `stdlib_op` | `str.fmt` | 3 | 3 | 3 | 2 | 3 | 3 | 3 | 3 | **2.88** | `["str", ".f", "mt"]` |
| `stdlib_op` | `str.split` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["str", ".split"]` |
| `stdlib_op` | `str.match` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["str", ".match"]` |
| `stdlib_op` | `net.get` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["net", ".get"]` |
| `stdlib_op` | `net.get_raw` | 3 | 3 | 3 | 3 | 3 | 3 | 3 | 3 | **3.00** | `["net", ".get", "_raw"]` |
| `stdlib_op` | `net.post` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["net", ".post"]` |
| `stdlib_op` | `fs.read` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["fs", ".read"]` |
| `stdlib_op` | `fs.write` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["fs", ".write"]` |
| `stdlib_op` | `db.query` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["db", ".query"]` |
| `stdlib_op` | `db.exec` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["db", ".exec"]` |
| `stdlib_op` | `sys.env` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["sys", ".env"]` |
| `stdlib_op` | `sys.secret` | 2 | 2 | 3 | 2 | 2 | 2 | 2 | 3 | **2.25** | `["sys", ".secret"]` |
| `stdlib_op` | `sys.sleep` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["sys", ".sleep"]` |
| `stdlib_op` | `llm.call` | 3 | 3 | 3 | 3 | 3 | 3 | 3 | 3 | **3.00** | `["ll", "m", ".call"]` |
| `stdlib_op` | `ext.call` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["ext", ".call"]` |
| `stdlib_op` | `auth.mint` | 3 | 3 | 3 | 3 | 3 | 3 | 3 | 3 | **3.00** | `["auth", ".m", "int"]` |
| `stdlib_op` | `auth.claims` | 3 | 3 | 3 | 4 | 3 | 3 | 4 | 3 | **3.25** | `["auth", ".claim", "s"]` |
| `stdlib_op` | `assert.eq` | 2 | 2 | 3 | 2 | 2 | 2 | 2 | 2 | **2.12** | `["assert", ".eq"]` |
| `stdlib_op` | `assert.ok` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["assert", ".ok"]` |
| `ctrl_op` | `try` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["try"]` |
| `ctrl_op` | `need` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["need"]` |
| `ctrl_op` | `jmp` | 1 | 1 | 2 | 1 | 1 | 1 | 1 | 1 | **1.12** | `["jmp"]` |
| `ctrl_op` | `br` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["br"]` |
| `ctrl_op` | `ret` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["ret"]` |
| `ctrl_op` | `trap` | 1 | 1 | 2 | 1 | 1 | 1 | 1 | 2 | **1.25** | `["trap"]` |
| `ctrl_op` | `call` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["call"]` |
| `ctrl_op` | `spawn` | 1 | 1 | 2 | 1 | 1 | 1 | 1 | 1 | **1.12** | `["spawn"]` |
| `ctrl_op` | `join` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["join"]` |
| `ctrl_op` | `validate` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["validate"]` |
| `ctrl_op` | `ask` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["ask"]` |
| `ctrl_op` | `gate` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["gate"]` |
| `ctrl_op` | `emit` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["emit"]` |
| `ctrl_op` | `decreases` | 2 | 3 | 2 | 3 | 3 | 3 | 2 | 3 | **2.62** | `["de", "creases"]` |
| `header` | `#cap` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "cap"]` |
| `header` | `#ext` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "ext"]` |
| `header` | `#schema` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "schema"]` |
| `header` | `#authority` | 2 | 2 | 3 | 2 | 2 | 2 | 2 | 3 | **2.25** | `["#", "authority"]` |
| `header` | `#why` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "why"]` |
| `header` | `#mock` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "mock"]` |
| `header` | `#sec` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["#", "sec"]` |
| `header` | `!diverge` | 3 | 3 | 4 | 4 | 3 | 3 | 3 | 4 | **3.38** | `["!", "div", "erge"]` |
| `type` | `i64` | 2 | 2 | 2 | 2 | 2 | 3 | 2 | 2 | **2.12** | `["i", "64"]` |
| `type` | `f64` | 2 | 2 | 2 | 2 | 2 | 3 | 2 | 2 | **2.12** | `["f", "64"]` |
| `type` | `bool` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["bool"]` |
| `type` | `str` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["str"]` |
| `type` | `bytes` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["bytes"]` |
| `type` | `unit` | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | **1.00** | `["unit"]` |
| `type` | `arr<i64>` | 4 | 4 | 4 | 4 | 4 | 5 | 4 | 4 | **4.12** | `["arr", "<i", "64", ">"]` |
| `type` | `opt<str>` | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | **4.00** | `["opt", "<", "str", ">"]` |
| `type` | `res<i64,str>` | 5 | 5 | 6 | 5 | 5 | 6 | 5 | 5 | **5.25** | `["res", "<i", "64", ",str", ">"]` |
| `type` | `res<str,str>` | 5 | 5 | 6 | 5 | 5 | 5 | 5 | 5 | **5.12** | `["res", "<", "str", ",str", ">"]` |
| `type` | `map<str,i64>` | 6 | 6 | 6 | 6 | 6 | 7 | 6 | 6 | **6.12** | `["map", "<", "str", ",i", "64", ">"]` |
| `type` | `tainted<str>` | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | **5.00** | `["ta", "inted", "<", "str", ">"]` |
| `type` | `secret<str>` | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | **4.00** | `["secret", "<", "str", ">"]` |
| `type` | `auth<Session>` | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | **4.00** | `["auth", "<", "Session", ">"]` |
| `handle` | `r0` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["r", "0"]` |
| `handle` | `r14` | 2 | 2 | 2 | 2 | 2 | 3 | 2 | 2 | **2.12** | `["r", "14"]` |
| `handle` | `r201` | 2 | 2 | 2 | 2 | 2 | 4 | 2 | 2 | **2.25** | `["r", "201"]` |
| `handle` | `@0` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["@", "0"]` |
| `handle` | `@loop` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["@", "loop"]` |
| `handle` | `@fail` | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | **2.00** | `["@", "fail"]` |
| `handle` | `_:unit = ` | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | **4.00** | `["_:", "unit", " =", " "]` |
| `diag` | `V1|ERR|L14|C08|TYPE_MISMATCH|exp=i64|got=str` | 22 | 21 | 23 | 20 | 21 | 24 | 21 | 22 | **21.75** | `["V", "1", "|", "ERR", "|", "L", "14", "|", "C", "08", "|", "TYPE", "_M", "ISM", "ATCH", "|", "exp", "=i", "64", "|", "got", "=str"]` |

**Core Pure + Control Opcode Mean:** `1.12` tokens/opcode across 8 encodings. **Outliers (>1.0 avg):** 59/95.

## 1B. A/B Syntax Candidate Comparison (o200k_base & 8-Vocab Mean)

| Comparison | Current v0.1 | Current Avg | Candidate | Candidate Avg | Delta |
| :--- | :--- | :---: | :--- | :---: | :---: |
| Result type syntax | `res<i64,str>` | 5.25 | `i64!str` | 4.12 | -1.12 |
| Result type parens | `res<i64,str>` | 5.25 | `res(i64,str)` | 5.25 | +0.00 |
| Option type syntax | `opt<PriceItem>` | 5.00 | `PriceItem?` | 3.00 | -2.00 |
| Array type syntax | `arr<PriceItem>` | 5.00 | `[PriceItem]` | 4.00 | -1.00 |
| Assignment spacing | `  r10:i64 = add r4 r9` | 11.25 | `  r10:i64=add r4 r9` | 10.88 | -0.38 |
| Type-first SSA assign | `  r10:i64 = add r4 r9` | 11.25 | `  i64 r10 = add r4 r9` | 11.25 | +0.00 |
| Void effect discard | `  _:unit = emit warn r10` | 8.38 | `  _ = emit warn r10` | 7.12 | -1.25 |
| Dotted vs flat opcode (net) | `net.get` | 2.00 | `get` | 1.00 | -1.00 |
| Dotted vs flat opcode (arr) | `arr.get` | 2.00 | `idx` | 1.00 | -1.00 |
| Dotted vs underscore (db) | `db.query` | 2.00 | `db_query` | 2.00 | +0.00 |
| Tainted type wrapper | `tainted<str>` | 5.00 | `raw<str>` | 4.00 | -1.00 |
| Checked add naming | `add.chk` | 2.25 | `cadd` | 2.00 | -0.25 |
| Branch comparison split | `br r5 @body @done` | 7.00 | `br_lt r3 r2 @body @done` | 10.12 | +3.12 |

## 2. 5-Task Cross-Language Benchmark (CIA vs. Rust vs. Python)

Every implementation preserves full error handling, validation, security checks, and one unit/security test (`benchmarks/SPEC_EQUIVALENCE.md`).

| Task | Lang | Lines | Bytes | o200k_base | cl100k_base | deepseek_v4 | kimi_k3 | glm5 | qwen3_5 | llama4 | mistral_v15 | 8-Vocab Mean |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `01_price_drop_poller` | **CIA** | 151 | 4545 | 1819 | 1817 | 1927 | 1837 | 1817 | 2013 | 1821 | 1855 | **1863.2** |
| `01_price_drop_poller` | **Rust** | 167 | 5286 | 1354 | 1354 | 1443 | 1353 | 1354 | 1539 | 1354 | 1376 | **1390.9** |
| `01_price_drop_poller` | **Python** | 104 | 3214 | 838 | 834 | 892 | 841 | 834 | 909 | 837 | 850 | **854.4** |
| `02_sqlite_invoice_crud` | **CIA** | 80 | 2583 | 977 | 971 | 1030 | 990 | 971 | 1048 | 977 | 996 | **995.0** |
| `02_sqlite_invoice_crud` | **Rust** | 101 | 3030 | 768 | 766 | 813 | 774 | 766 | 871 | 768 | 781 | **788.4** |
| `02_sqlite_invoice_crud` | **Python** | 76 | 2238 | 563 | 559 | 609 | 575 | 559 | 620 | 565 | 574 | **578.0** |
| `03_rbac_auth_guard` | **CIA** | 75 | 2321 | 833 | 825 | 895 | 844 | 826 | 883 | 834 | 854 | **849.2** |
| `03_rbac_auth_guard` | **Rust** | 100 | 3019 | 768 | 761 | 818 | 766 | 762 | 868 | 768 | 781 | **786.5** |
| `03_rbac_auth_guard` | **Python** | 73 | 2193 | 541 | 537 | 583 | 542 | 538 | 594 | 539 | 550 | **553.0** |
| `04_http_retry_backoff` | **CIA** | 72 | 2085 | 831 | 813 | 867 | 821 | 816 | 918 | 828 | 851 | **843.1** |
| `04_http_retry_backoff` | **Rust** | 61 | 1714 | 465 | 459 | 504 | 465 | 463 | 546 | 465 | 481 | **481.0** |
| `04_http_retry_backoff` | **Python** | 62 | 1563 | 376 | 363 | 396 | 378 | 365 | 427 | 375 | 392 | **384.0** |
| `05_json_filter_aggregate` | **CIA** | 67 | 1996 | 776 | 769 | 820 | 779 | 769 | 874 | 773 | 793 | **794.1** |
| `05_json_filter_aggregate` | **Rust** | 51 | 1620 | 438 | 437 | 476 | 439 | 437 | 505 | 435 | 444 | **451.4** |
| `05_json_filter_aggregate` | **Python** | 47 | 1481 | 381 | 378 | 413 | 383 | 378 | 422 | 379 | 385 | **389.9** |

### Aggregate Totals (`o200k_base`)

- **CIA Total:** `5236` tokens
- **Rust Total:** `3793` tokens (CIA delta vs. Rust: **`+38.0%`**, CIA wins `0/5` tasks)
- **Python Total:** `2699` tokens (CIA delta vs. Python: **`+94.0%`**)

## 3. CIA Semantic vs. Structural Token Density (`o200k_base`)

Tests the `arXiv:2604.07502` semantic-density hypothesis: verifying how much of CIA is lean structural SSA vs. rich domain identifiers/SQL/messages.

| Task | Full File Tokens | Structural Tokens (est.) | Semantic Tokens (est.) | Semantic Share |
| :--- | :---: | :---: | :---: | :---: |
| `01_price_drop_poller` | 1819 | 968 | 383 | **28.3%** |
| `02_sqlite_invoice_crud` | 977 | 443 | 276 | **38.4%** |
| `03_rbac_auth_guard` | 833 | 362 | 252 | **41.0%** |
| `04_http_retry_backoff` | 831 | 476 | 139 | **22.6%** |
| `05_json_filter_aggregate` | 776 | 421 | 183 | **30.3%** |

## 4. Parameterized 10-Turn Session Cache-Economics Model (Analytical Projection)

> **NOTE:** Unlike Sections 1–3 (exact measured token counts), this section is an **analytical model** combining the measured Task 01–05 total codebase size with explicit session assumptions:

- **CIA Session Model:** `2,000`-token cached spec + frozen `5236`-token dossier; 10 turns; each turn appends `120` uncached input tokens (compact diagnostics + SSP reply) and emits `140` output tokens (append-only `PATCH` delta); 95% prefix cache hit on turns 2–10.
- **Rust Session Model:** `12,000`-token system/tool/policy prompt + `3793`-token codebase; 10 turns; 4 full-file cache-busting re-reads + verbose Cargo error logs (`1,200` fresh input tokens/turn avg) and `420` output tokens/turn (full-block edits + prose).

| Model ID (from `tiktoken::pricing`) | CIA 10-Turn Est. USD | Rust 10-Turn Est. USD | Modeled Cost Reduction |
| :--- | :---: | :---: | :---: |
| `gpt-6-sol` | `$0.04577` | `$0.14688` | **68.8%** |
| `gpt-5` | `$0.03386` | `$0.10755` | **68.5%** |
| `gpt-4o` | `$0.12820` | `$0.26786` | **52.1%** |
| `claude-opus-5.5` | `$0.07664` | `$0.27481` | **72.1%** |
| `claude-sonnet-5.5` | `$0.03832` | `$0.13741` | **72.1%** |

## 5. Step 1 Automated Gate Summary

- **Gate Classification:** **`RETHINK`** (CIA won `0/5` tasks vs. Rust on `o200k_base`; aggregate delta `+38.0%`; core opcode mean `1.12` tokens).
