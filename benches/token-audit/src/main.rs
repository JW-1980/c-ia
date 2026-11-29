//! CIA Step 1 Empirical Tokenizer & Semantic-Density Audit Tool
//!
//! Runs four reproducible offline audits using `tiktoken` v5 embedded vocabularies:
//!   1. Atomic BPE Split Audit (every CIA v0.1 opcode, type, header, register, label + A/B variants)
//!   2. 5-Task Cross-Language Token Comparison (CIA vs. Rust vs. Python across 8 encodings)
//!   3. Semantic vs. Structural Token Density Breakdown on CIA benchmarks
//!   4. Parameterized 10-Turn Append-Only Patch vs. Full-File Rewrite Cache-Economics Model
//!
//! Outputs:
//!   - Human-readable console summary
//!   - `results/audit_report.md` (full Markdown report for humans & review panels)
//!   - `results/audit_results.json` (structured JSON for downstream AI coding agents)

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// Target modern BPE vocabularies embedded in `tiktoken` v5.
/// Filtered dynamically against `tiktoken::list_encodings()` so subset feature builds never panic.
const TARGET_ENCODINGS: &[&str] = &[
    "o200k_base",
    "cl100k_base",
    "deepseek_v4",
    "kimi_k3",
    "glm5",
    "qwen3_5",
    "llama4",
    "mistral_v15",
];

/// The 5 apples-to-apples benchmark tasks in `benchmarks/`.
const TASKS: &[(&str, &str)] = &[
    ("01_price_drop_poller", "PriceDrop Poller (Concurrent HTTP + SQLite + Alert)"),
    ("02_sqlite_invoice_crud", "SQLite Invoice CRUD + Taint Validation"),
    ("03_rbac_auth_guard", "Multi-Tenant RBAC Auth Guard (IDOR + Secret Hygiene)"),
    ("04_http_retry_backoff", "Bounded HTTP Retry + Exponential Backoff"),
    ("05_json_filter_aggregate", "JSON Order Filter + External Wasm VAT Sum"),
];

/// Atomic CIA v0.1 syntax constructs audited for BPE splitting.
/// Format: (category, snippet)
const SYNTAX_ATOMS: &[(&str, &str)] = &[
    // Pure arithmetic, logic, comparisons
    ("pure_op", "add"),
    ("pure_op", "sub"),
    ("pure_op", "mul"),
    ("pure_op", "div"),
    ("pure_op", "mod"),
    ("pure_op", "add.chk"),
    ("pure_op", "eq"),
    ("pure_op", "ne"),
    ("pure_op", "lt"),
    ("pure_op", "le"),
    ("pure_op", "gt"),
    ("pure_op", "ge"),
    ("pure_op", "and"),
    ("pure_op", "or"),
    ("pure_op", "xor"),
    ("pure_op", "not"),
    ("pure_op", "ok"),
    ("pure_op", "err"),
    ("pure_op", "some"),
    ("pure_op", "none"),
    ("pure_op", "is_err"),
    ("pure_op", "len"),
    ("pure_op", "field"),
    ("pure_op", "new"),
    // Dotted stdlib & I/O opcodes
    ("stdlib_op", "arr.new"),
    ("stdlib_op", "arr.push"),
    ("stdlib_op", "arr.get"),
    ("stdlib_op", "map.new"),
    ("stdlib_op", "map.get"),
    ("stdlib_op", "map.set"),
    ("stdlib_op", "json.parse"),
    ("stdlib_op", "json.dump"),
    ("stdlib_op", "str.fmt"),
    ("stdlib_op", "str.split"),
    ("stdlib_op", "str.match"),
    ("stdlib_op", "net.get"),
    ("stdlib_op", "net.get_raw"),
    ("stdlib_op", "net.post"),
    ("stdlib_op", "fs.read"),
    ("stdlib_op", "fs.write"),
    ("stdlib_op", "db.query"),
    ("stdlib_op", "db.exec"),
    ("stdlib_op", "sys.env"),
    ("stdlib_op", "sys.secret"),
    ("stdlib_op", "sys.sleep"),
    ("stdlib_op", "llm.call"),
    ("stdlib_op", "ext.call"),
    ("stdlib_op", "auth.mint"),
    ("stdlib_op", "auth.claims"),
    ("stdlib_op", "assert.eq"),
    ("stdlib_op", "assert.ok"),
    // Control flow, effects & verification
    ("ctrl_op", "try"),
    ("ctrl_op", "need"),
    ("ctrl_op", "jmp"),
    ("ctrl_op", "br"),
    ("ctrl_op", "ret"),
    ("ctrl_op", "trap"),
    ("ctrl_op", "call"),
    ("ctrl_op", "spawn"),
    ("ctrl_op", "join"),
    ("ctrl_op", "validate"),
    ("ctrl_op", "ask"),
    ("ctrl_op", "gate"),
    ("ctrl_op", "emit"),
    ("ctrl_op", "decreases"),
    // Headers & section markers
    ("header", "#cap"),
    ("header", "#ext"),
    ("header", "#schema"),
    ("header", "#authority"),
    ("header", "#why"),
    ("header", "#mock"),
    ("header", "#sec"),
    ("header", "!diverge"),
    // Types & security primitives
    ("type", "i64"),
    ("type", "f64"),
    ("type", "bool"),
    ("type", "str"),
    ("type", "bytes"),
    ("type", "unit"),
    ("type", "arr<i64>"),
    ("type", "opt<str>"),
    ("type", "res<i64,str>"),
    ("type", "res<str,str>"),
    ("type", "map<str,i64>"),
    ("type", "tainted<str>"),
    ("type", "secret<str>"),
    ("type", "auth<Session>"),
    // Register handles & block labels (testing non-sequential immutability)
    ("handle", "r0"),
    ("handle", "r14"),
    ("handle", "r201"),
    ("handle", "@0"),
    ("handle", "@loop"),
    ("handle", "@fail"),
    ("handle", "_:unit = "),
    // Machine-first diagnostic tuple
    ("diag", "V1|ERR|L14|C08|TYPE_MISMATCH|exp=i64|got=str"),
];

/// Concrete A/B syntax candidates to empirically measure token-saving alternatives
/// without sacrificing semantic clarity.
/// Format: (comparison_name, current_v01, candidate_alt)
const AB_SYNTAX_PAIRS: &[(&str, &str, &str)] = &[
    ("Result type syntax", "res<i64,str>", "i64!str"),
    ("Result type parens", "res<i64,str>", "res(i64,str)"),
    ("Option type syntax", "opt<PriceItem>", "PriceItem?"),
    ("Array type syntax", "arr<PriceItem>", "[PriceItem]"),
    ("Assignment spacing", "  r10:i64 = add r4 r9", "  r10:i64=add r4 r9"),
    ("Type-first SSA assign", "  r10:i64 = add r4 r9", "  i64 r10 = add r4 r9"),
    ("Void effect discard", "  _:unit = emit warn r10", "  _ = emit warn r10"),
    ("Dotted vs flat opcode (net)", "net.get", "get"),
    ("Dotted vs flat opcode (arr)", "arr.get", "idx"),
    ("Dotted vs underscore (db)", "db.query", "db_query"),
    ("Tainted type wrapper", "tainted<str>", "raw<str>"),
    ("Checked add naming", "add.chk", "cadd"),
    ("Branch comparison split", "br r5 @body @done", "br_lt r3 r2 @body @done"),
];

/// Escape a Rust string safely for JSON output (zero external dependencies).
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Decode each BPE token ID individually to visualize exact splits.
fn decode_pieces(enc: &tiktoken::CoreBpe, text: &str) -> Vec<String> {
    enc.encode(text)
        .into_iter()
        .map(|id| {
            let bytes = enc.decode(&[id]);
            String::from_utf8_lossy(&bytes).into_owned()
        })
        .collect()
}

/// Rough structural vs. semantic token classifier for CIA source lines.
/// Separates:
///   - `structural_text`: opcodes, types, registers (`rN`), block labels (`@L`), headers, punctuation
///   - `semantic_text`: descriptive function/schema/field names, `#why` text, string literals (SQL/messages)
fn split_cia_structural_vs_semantic(src: &str) -> (String, String) {
    let mut structural = String::new();
    let mut semantic = String::new();

    const KEYWORDS: &[&str] = &[
        "F", "T", "M", "add", "sub", "mul", "div", "mod", "add.chk", "eq", "ne", "lt", "le", "gt",
        "ge", "and", "or", "xor", "not", "ok", "err", "some", "none", "is_err", "len", "field",
        "new", "arr.new", "arr.push", "arr.get", "map.new", "map.get", "map.set", "json.parse",
        "json.dump", "str.fmt", "str.split", "str.match", "net.get", "net.get_raw", "net.post",
        "fs.read", "fs.write", "db.query", "db.exec", "sys.env", "sys.secret", "sys.sleep",
        "llm.call", "ext.call", "auth.mint", "auth.claims", "assert.eq", "assert.ok", "try",
        "need", "jmp", "br", "ret", "trap", "call", "spawn", "join", "validate", "ask", "gate",
        "emit", "decreases", "taint", "i64", "f64", "bool", "str", "bytes", "unit", "arr", "opt",
        "res", "map", "task", "tainted", "secret", "auth", "wasm", "c", "ipc", "warn", "->",
    ];

    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Pull string literals directly into semantic bucket
        let mut in_str = false;
        let mut escaped = false;
        let mut cur_str = String::new();
        let mut outside = String::new();

        for ch in trimmed.chars() {
            if in_str {
                cur_str.push(ch);
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_str = false;
                    semantic.push_str(&cur_str);
                    semantic.push(' ');
                    cur_str.clear();
                }
            } else if ch == '"' {
                in_str = true;
                cur_str.push(ch);
            } else {
                outside.push(ch);
            }
        }

        for tok in outside.split(|c: char| {
            c.is_whitespace() || matches!(c, '(' | ')' | '{' | '}' | '<' | '>' | ',' | ':' | '=')
        }) {
            if tok.is_empty() {
                continue;
            }
            let is_reg = tok.starts_with('r') && tok.len() > 1 && tok[1..].chars().all(|c| c.is_ascii_digit());
            let is_num = tok.chars().all(|c| c.is_ascii_digit() || c == '-');
            let is_header = tok.starts_with('#') || tok.starts_with('!');
            let is_label = tok.starts_with('@');
            let is_kw = KEYWORDS.contains(&tok) || tok == "_";

            if is_reg || is_num || is_header || is_label || is_kw {
                structural.push_str(tok);
                structural.push(' ');
            } else {
                semantic.push_str(tok);
                semantic.push(' ');
            }
        }
    }

    (structural, semantic)
}

fn main() {
    let available = tiktoken::list_encodings();
    let encodings: Vec<&str> = TARGET_ENCODINGS
        .iter()
        .copied()
        .filter(|name| available.contains(name))
        .collect();

    if encodings.is_empty() {
        eprintln!("ERROR: No target encodings available in tiktoken crate.");
        std::process::exit(1);
    }

    let mut md = String::new();
    let mut json = String::new();
    json.push_str("{\n");
    let _ = writeln!(
        json,
        "  \"encodings\": [{}],",
        encodings
            .iter()
            .map(|e| json_escape(e))
            .collect::<Vec<_>>()
            .join(", ")
    );

    let _ = writeln!(md, "# CIA Step 1 — Empirical Tokenizer Audit Report\n");
    let _ = writeln!(
        md,
        "> **Status:** EXECUTED via Rust `tiktoken` v5 (offline embedded vocabularies)  "
    );
    let _ = writeln!(
        md,
        "> **Encodings Audited ({}):** `{}`  ",
        encodings.len(),
        encodings.join("`, `")
    );
    let _ = writeln!(
        md,
        "> **Caveat:** Anthropic Claude and Google Gemini do not publish `tiktoken`-compatible offline vocabularies; `o200k_base` is only a proxy for those providers.\n"
    );

    // =========================================================================
    // AUDIT 1A: Atomic Syntax & Opcode BPE Split Audit
    // =========================================================================
    let _ = writeln!(md, "## 1A. Atomic Syntax & Opcode BPE Split Audit\n");
    let _ = writeln!(
        md,
        "Flags any CIA v0.1 construct that splits into `> 1` BPE token across modern vocabularies.\n"
    );
    let _ = write!(md, "| Category | Atom |");
    for enc_name in &encodings {
        let _ = write!(md, " {} |", enc_name);
    }
    let _ = writeln!(md, " Avg | o200k_base Split |");
    let _ = write!(md, "| :--- | :--- |");
    for _ in &encodings {
        let _ = write!(md, " :---: |");
    }
    let _ = writeln!(md, " :---: | :--- |");

    let primary_enc = tiktoken::get_encoding(encodings[0])
        .expect("primary encoding listed by tiktoken::list_encodings()");

    let mut multi_token_outliers: Vec<(&str, &str, f64, Vec<String>)> = Vec::new();
    let mut core_op_sum = 0.0f64;
    let mut core_op_cnt = 0usize;

    json.push_str("  \"syntax_atoms\": [\n");
    for (idx, (cat, atom)) in SYNTAX_ATOMS.iter().enumerate() {
        let mut counts = Vec::with_capacity(encodings.len());
        for enc_name in &encodings {
            let enc = tiktoken::get_encoding(enc_name)
                .expect("encoding listed by tiktoken::list_encodings()");
            counts.push(enc.count(atom));
        }
        let avg = counts.iter().sum::<usize>() as f64 / counts.len() as f64;
        let pieces = decode_pieces(primary_enc, atom);

        if *cat == "pure_op" || *cat == "ctrl_op" {
            core_op_sum += avg;
            core_op_cnt += 1;
        }
        if avg > 1.0 {
            multi_token_outliers.push((cat, atom, avg, pieces.clone()));
        }

        let _ = write!(md, "| `{}` | `{}` |", cat, atom);
        for c in &counts {
            let _ = write!(md, " {} |", c);
        }
        let _ = writeln!(md, " **{:.2}** | `{:?}` |", avg, pieces);

        let comma = if idx + 1 < SYNTAX_ATOMS.len() { "," } else { "" };
        let counts_json = encodings
            .iter()
            .zip(counts.iter())
            .map(|(k, v)| format!("{}: {}", json_escape(k), v))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            json,
            "    {{\"category\": {}, \"atom\": {}, \"avg_tokens\": {:.2}, \"counts\": {{{}}}}}{}",
            json_escape(cat),
            json_escape(atom),
            avg,
            counts_json,
            comma
        );
    }
    json.push_str("  ],\n");

    let avg_core_op = if core_op_cnt > 0 {
        core_op_sum / core_op_cnt as f64
    } else {
        0.0
    };
    let _ = writeln!(
        md,
        "\n**Core Pure + Control Opcode Mean:** `{:.2}` tokens/opcode across {} encodings. **Outliers (>1.0 avg):** {}/{}.\n",
        avg_core_op,
        encodings.len(),
        multi_token_outliers.len(),
        SYNTAX_ATOMS.len()
    );

    // =========================================================================
    // AUDIT 1B: A/B Syntax Alternatives
    // =========================================================================
    let _ = writeln!(md, "## 1B. A/B Syntax Candidate Comparison (o200k_base & 8-Vocab Mean)\n");
    let _ = writeln!(
        md,
        "| Comparison | Current v0.1 | Current Avg | Candidate | Candidate Avg | Delta |"
    );
    let _ = writeln!(md, "| :--- | :--- | :---: | :--- | :---: | :---: |");

    json.push_str("  \"ab_syntax\": [\n");
    for (idx, (name, cur, alt)) in AB_SYNTAX_PAIRS.iter().enumerate() {
        let mut cur_sum = 0usize;
        let mut alt_sum = 0usize;
        for enc_name in &encodings {
            let enc = tiktoken::get_encoding(enc_name)
                .expect("encoding listed by tiktoken::list_encodings()");
            cur_sum += enc.count(cur);
            alt_sum += enc.count(alt);
        }
        let cur_avg = cur_sum as f64 / encodings.len() as f64;
        let alt_avg = alt_sum as f64 / encodings.len() as f64;
        let delta = alt_avg - cur_avg;
        let _ = writeln!(
            md,
            "| {} | `{}` | {:.2} | `{}` | {:.2} | {:+.2} |",
            name, cur, cur_avg, alt, alt_avg, delta
        );
        let comma = if idx + 1 < AB_SYNTAX_PAIRS.len() { "," } else { "" };
        let _ = writeln!(
            json,
            "    {{\"name\": {}, \"current\": {}, \"current_avg\": {:.2}, \"candidate\": {}, \"candidate_avg\": {:.2}, \"delta\": {:.2}}}{}",
            json_escape(name),
            json_escape(cur),
            cur_avg,
            json_escape(alt),
            alt_avg,
            delta,
            comma
        );
    }
    json.push_str("  ],\n");

    // =========================================================================
    // AUDIT 2: 5-Task Cross-Language Benchmark (CIA vs. Rust vs. Python)
    // =========================================================================
    let _ = writeln!(md, "\n## 2. 5-Task Cross-Language Benchmark (CIA vs. Rust vs. Python)\n");
    let _ = writeln!(
        md,
        "Every implementation preserves full error handling, validation, security checks, and one unit/security test (`benchmarks/SPEC_EQUIVALENCE.md`).\n"
    );

    let mut total_cia_o200k = 0usize;
    let mut total_rs_o200k = 0usize;
    let mut total_py_o200k = 0usize;
    let mut cia_beats_rs_count = 0usize;

    let _ = write!(md, "| Task | Lang | Lines | Bytes |");
    for enc_name in &encodings {
        let _ = write!(md, " {} |", enc_name);
    }
    let _ = writeln!(md, " {}-Vocab Mean |", encodings.len());
    let _ = write!(md, "| :--- | :---: | :---: | :---: |");
    for _ in &encodings {
        let _ = write!(md, " :---: |");
    }
    let _ = writeln!(md, " :---: |");

    let mut semantic_rows: Vec<(String, usize, usize, usize)> = Vec::new();
    json.push_str("  \"benchmarks\": [\n");

    for (t_idx, (task_dir, task_title)) in TASKS.iter().enumerate() {
        let base = Path::new("benchmarks").join(task_dir);
        let langs = [("CIA", "task.cia"), ("Rust", "task.rs"), ("Python", "task.py")];

        let mut task_o200k = [0usize; 3];
        let mut lang_json_entries = Vec::new();

        for (l_idx, (lang_label, fname)) in langs.iter().enumerate() {
            let fpath = base.join(fname);
            let content = fs::read_to_string(&fpath).unwrap_or_else(|e| {
                eprintln!("ERROR reading {}: {}", fpath.display(), e);
                std::process::exit(1);
            });
            let lines = content.lines().count();
            let bytes = content.len();

            let mut per_enc = Vec::with_capacity(encodings.len());
            for enc_name in &encodings {
                let enc = tiktoken::get_encoding(enc_name)
                    .expect("encoding listed by tiktoken::list_encodings()");
                per_enc.push(enc.count(&content));
            }
            let mean = per_enc.iter().sum::<usize>() as f64 / per_enc.len() as f64;
            task_o200k[l_idx] = per_enc[0];

            if *lang_label == "CIA" {
                let (struct_txt, sem_txt) = split_cia_structural_vs_semantic(&content);
                let s_tok = primary_enc.count(&struct_txt);
                let sem_tok = primary_enc.count(&sem_txt);
                semantic_rows.push(((*task_dir).to_string(), per_enc[0], s_tok, sem_tok));
            }

            let _ = write!(md, "| `{}` | **{}** | {} | {} |", task_dir, lang_label, lines, bytes);
            for c in &per_enc {
                let _ = write!(md, " {} |", c);
            }
            let _ = writeln!(md, " **{:.1}** |", mean);

            let enc_map = encodings
                .iter()
                .zip(per_enc.iter())
                .map(|(k, v)| format!("{}: {}", json_escape(k), v))
                .collect::<Vec<_>>()
                .join(", ");
            lang_json_entries.push(format!(
                "{}: {{\"lines\": {}, \"bytes\": {}, \"mean_tokens\": {:.1}, \"tokens\": {{{}}}}}",
                json_escape(lang_label),
                lines,
                bytes,
                mean,
                enc_map
            ));
        }

        total_cia_o200k += task_o200k[0];
        total_rs_o200k += task_o200k[1];
        total_py_o200k += task_o200k[2];
        if task_o200k[0] < task_o200k[1] {
            cia_beats_rs_count += 1;
        }

        let comma = if t_idx + 1 < TASKS.len() { "," } else { "" };
        let _ = writeln!(
            json,
            "    {{\"id\": {}, \"title\": {}, \"languages\": {{{}}}}}{}",
            json_escape(task_dir),
            json_escape(task_title),
            lang_json_entries.join(", "),
            comma
        );
    }
    json.push_str("  ],\n");

    let delta_vs_rs = ((total_cia_o200k as f64 - total_rs_o200k as f64) / total_rs_o200k as f64) * 100.0;
    let delta_vs_py = ((total_cia_o200k as f64 - total_py_o200k as f64) / total_py_o200k as f64) * 100.0;

    let _ = writeln!(md, "\n### Aggregate Totals (`{}`)\n", encodings[0]);
    let _ = writeln!(md, "- **CIA Total:** `{}` tokens", total_cia_o200k);
    let _ = writeln!(
        md,
        "- **Rust Total:** `{}` tokens (CIA delta vs. Rust: **`{:+.1}%`**, CIA wins `{}/5` tasks)",
        total_rs_o200k, delta_vs_rs, cia_beats_rs_count
    );
    let _ = writeln!(
        md,
        "- **Python Total:** `{}` tokens (CIA delta vs. Python: **`{:+.1}%`**)\n",
        total_py_o200k, delta_vs_py
    );

    // =========================================================================
    // AUDIT 3: Semantic vs. Structural Token Breakdown (CIA)
    // =========================================================================
    let _ = writeln!(md, "## 3. CIA Semantic vs. Structural Token Density (`{}`)\n", encodings[0]);
    let _ = writeln!(
        md,
        "Tests the `arXiv:2604.07502` semantic-density hypothesis: verifying how much of CIA is lean structural SSA vs. rich domain identifiers/SQL/messages.\n"
    );
    let _ = writeln!(
        md,
        "| Task | Full File Tokens | Structural Tokens (est.) | Semantic Tokens (est.) | Semantic Share |"
    );
    let _ = writeln!(md, "| :--- | :---: | :---: | :---: | :---: |");
    for (tname, full, st, sem) in &semantic_rows {
        let denom = (*st + *sem).max(1) as f64;
        let share = (*sem as f64 / denom) * 100.0;
        let _ = writeln!(md, "| `{}` | {} | {} | {} | **{:.1}%** |", tname, full, st, sem, share);
    }

    // =========================================================================
    // AUDIT 4: Parameterized 10-Turn Session Cache-Economics Model
    // =========================================================================
    let _ = writeln!(
        md,
        "\n## 4. Parameterized 10-Turn Session Cache-Economics Model (Analytical Projection)\n"
    );
    let _ = writeln!(
        md,
        "> **NOTE:** Unlike Sections 1–3 (exact measured token counts), this section is an **analytical model** combining the measured Task 01–05 total codebase size with explicit session assumptions:\n"
    );
    let _ = writeln!(md, "- **CIA Session Model:** `2,000`-token cached spec + frozen `{}`-token dossier; 10 turns; each turn appends `120` uncached input tokens (compact diagnostics + SSP reply) and emits `140` output tokens (append-only `PATCH` delta); 95% prefix cache hit on turns 2–10.", total_cia_o200k);
    let _ = writeln!(md, "- **Rust Session Model:** `12,000`-token system/tool/policy prompt + `{}`-token codebase; 10 turns; 4 full-file cache-busting re-reads + verbose Cargo error logs (`1,200` fresh input tokens/turn avg) and `420` output tokens/turn (full-block edits + prose).\n", total_rs_o200k);

    let cia_prefix = 2_000u64 + total_cia_o200k as u64;
    let cia_uncached_in = cia_prefix + 10 * 120;
    let cia_cached_in = 9 * cia_prefix + (0..9u64).map(|t| t * 260).sum::<u64>();
    let cia_out = 10 * 140u64;

    let rs_prefix = 12_000u64 + total_rs_o200k as u64;
    let rs_uncached_in = rs_prefix + 10 * 1_200 + 4 * (total_rs_o200k as u64);
    let rs_cached_in = 6 * rs_prefix;
    let rs_out = 10 * 420u64;

    let _ = writeln!(
        md,
        "| Model ID (from `tiktoken::pricing`) | CIA 10-Turn Est. USD | Rust 10-Turn Est. USD | Modeled Cost Reduction |"
    );
    let _ = writeln!(md, "| :--- | :---: | :---: | :---: |");

    let sample_models = [
        "gpt-6-sol",
        "gpt-5",
        "gpt-4o",
        "claude-opus-5.5",
        "claude-sonnet-5.5",
        "deepseek-v4",
        "deepseek-chat",
    ];
    let mut priced_any = false;
    for model_id in sample_models {
        if let Some(m) = tiktoken::pricing::get_model(model_id) {
            priced_any = true;
            let cia_usd = m.estimate_cost_with_cache(cia_uncached_in, cia_cached_in, cia_out);
            let rs_usd = m.estimate_cost_with_cache(rs_uncached_in, rs_cached_in, rs_out);
            let reduction = if rs_usd > 0.0 {
                (1.0 - (cia_usd / rs_usd)) * 100.0
            } else {
                0.0
            };
            let _ = writeln!(
                md,
                "| `{}` | `${:.5}` | `${:.5}` | **{:.1}%** |",
                model_id, cia_usd, rs_usd, reduction
            );
        }
    }
    if !priced_any {
        let _ = writeln!(
            md,
            "| *(fallback: $2/1M in, $0.20/1M cached, $10/1M out)* | `${:.5}` | `${:.5}` | **{:.1}%** |",
            (cia_uncached_in as f64 * 2.0 + cia_cached_in as f64 * 0.2 + cia_out as f64 * 10.0) / 1e6,
            (rs_uncached_in as f64 * 2.0 + rs_cached_in as f64 * 0.2 + rs_out as f64 * 10.0) / 1e6,
            (1.0 - ((cia_uncached_in as f64 * 2.0 + cia_cached_in as f64 * 0.2 + cia_out as f64 * 10.0)
                / (rs_uncached_in as f64 * 2.0 + rs_cached_in as f64 * 0.2 + rs_out as f64 * 10.0)))
                * 100.0
        );
    }

    // Decision Gate verdict
    let verdict = if cia_beats_rs_count >= 4 && avg_core_op <= 1.3 {
        "PASS"
    } else if delta_vs_rs <= 15.0 {
        "TUNE"
    } else {
        "RETHINK"
    };
    let _ = writeln!(md, "\n## 5. Step 1 Automated Gate Summary\n");
    let _ = writeln!(
        md,
        "- **Gate Classification:** **`{}`** (CIA won `{}/5` tasks vs. Rust on `{}`; aggregate delta `{:+.1}%`; core opcode mean `{:.2}` tokens).",
        verdict, cia_beats_rs_count, encodings[0], delta_vs_rs, avg_core_op
    );

    let _ = writeln!(
        json,
        "  \"summary\": {{\"primary_encoding\": {}, \"cia_total\": {}, \"rust_total\": {}, \"python_total\": {}, \"delta_vs_rust_pct\": {:.2}, \"delta_vs_python_pct\": {:.2}, \"cia_beats_rust_tasks\": {}, \"core_opcode_mean\": {:.2}, \"gate_verdict\": {}}}",
        json_escape(encodings[0]),
        total_cia_o200k,
        total_rs_o200k,
        total_py_o200k,
        delta_vs_rs,
        delta_vs_py,
        cia_beats_rs_count,
        avg_core_op,
        json_escape(verdict)
    );
    json.push_str("}\n");

    // Persist outputs
    fs::create_dir_all("results").expect("create results dir");
    fs::write("results/audit_report.md", &md).expect("write results/audit_report.md");
    fs::write("results/audit_results.json", &json).expect("write results/audit_results.json");

    // Console summary
    println!("=== CIA Step 1 Empirical Tokenizer Audit Complete ===");
    println!("Encodings audited ({}): {}", encodings.len(), encodings.join(", "));
    println!("Core opcode mean: {:.2} tokens | Multi-token atoms: {}/{}", avg_core_op, multi_token_outliers.len(), SYNTAX_ATOMS.len());
    println!(
        "5-Task Totals ({}): CIA={} | Rust={} ({:+.1}%) | Python={} ({:+.1}%)",
        encodings[0], total_cia_o200k, total_rs_o200k, delta_vs_rs, total_py_o200k, delta_vs_py
    );
    println!("Step 1 Gate Classification: {}", verdict);
    println!("Wrote: results/audit_report.md");
    println!("Wrote: results/audit_results.json");
}
