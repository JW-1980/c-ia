# Cross-Model Review Log

Three models reviewed the parser in one pass on 2026-11-29. Each saw the same two files (`crates/cia-syntax/src/parser.rs`, `lexer.rs`) and was told to report only real bugs: panics, infinite loops, silently dropped lines, and recovery that swallows a declaration.

| Model | Verdict | Distinct findings |
| :--- | :--- | :--- |
| `deeprelay/Kimi-k3.1-pro` | 7 bugs | recovery swallowing declarations; `new { }` field recovery; schema-field loop |
| `deeprelay/deepseek-v4.1-flash` | 8 bugs | `parse_type` eating `}`/newline; oracle rows dropped silently; directive word boundary; `#why` across directives |
| `deeprelay/glm-5.4` | 8 findings | same core, plus: unterminated block swallows the next header, UTF-8 escape panic in the lexer, `F` with two spaces |

**Agreement.** All three independently found the same top bug: *terminator and instruction recovery swallowed the next declaration header*, so one typo cost the agent a whole function and produced one bogus error per following line. Two also found the `parse_type` catch-all consuming the newline or `}`.

**Disagreement.** Kimi and DeepSeek reported no panic; GLM reported a lexer panic on a backslash before a multibyte character. GLM is right — `lexer.rs` advances one byte after `\` and then indexes `source[c.i..]`, which can split a UTF-8 sequence. It is unreproduced by the test corpus but real.

**What was fixed in response** (all in this commit):

1. `skip_line` → `skip_line_bounded`, which stops before any `F`/`T`/`M`/`O`/`#`/`@label`. Fixed 6 of the 8 recovery findings.
2. `parse_type` no longer consumes a structural token on error (newline, `}`, boundary).
3. `parse` became lossless: `parse_lossy` always returns the partial AST plus diagnostics; `parse` wraps it. The lexer now returns `(tokens, diagnostics)` instead of aborting, so one bad character cannot throw away the file.
4. The schema field loop got a documented progress guard with an absolute ceiling — this was a genuine **hang/crash**: the no-progress branch could spin until allocation failure (found by the test I wrote from DeepSeek's finding, not by the reviewer directly).
5. `is_decl_boundary` accepts tabs and repeated spaces; directive matching requires a word boundary (`#capabilities` no longer lexes as `#cap` + `abilities`).
6. `#why` is cleared by any intervening directive.
7. Oracle `#in`/`#err` rows without content now emit a diagnostic instead of vanishing.

**Not fixed, and why.** The UTF-8 escape panic needs a byte-vs-char fix in `lexer.rs`; it is recorded here and in the issue list rather than quietly patched, because it interacts with the string-escape rework. `#schema` with a bad name now parses and reports `RESERVED_NAME` instead of cascading.

**Read the reviews as evidence, not authority.** None of the three ran the code; every finding above was reproduced with a test before being fixed, and two of the three "no panic" verdicts were wrong. That asymmetry — reviewers are cheap, reproduction is not — is why the recovery suite exists.
