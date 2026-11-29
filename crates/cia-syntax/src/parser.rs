//! Recursive-descent LL(1) parser — one token of lookahead (§27.2).
//!
//! Mirrors the FDD §16.1 grammar. Produces a `File` that represents every
//! declaration kind; nothing is silently dropped. Error recovery: on an
//! unexpected token, skip to the next `F`/`T`/`O`/`M` declaration boundary and
//! resume, so the agent sees every parse error in one pass.
//!
//! Two grammar details the AST needs and the §16.1 draft omitted:
//!   * `try` / `need` name a label in *argument* position, so a label can be an
//!     [`Atom`] even though terminators carry their own `JumpTarget`.
//!   * `new Schema { field: atom, … }` appears in the canonical example and the
//!     corpus; it is parsed as [`Opcode::New`].
//! An opcode the table does not define still produces an instruction
//! ([`Opcode::Unknown`]) **and** an `UNKNOWN_OPCODE` diagnostic, so the verifier
//! never sees a silently dropped line.

use crate::ast::*;
use crate::diag::{Diagnostic, Severity};
use crate::lexer::{self, Spanned, Token};
use crate::span::Span;
use crate::types::{code, BlockId, Reg};

/// Parse a source string. Returns the typed AST, or every diagnostic found.
pub fn parse(source: &str) -> Result<File, Vec<Diagnostic>> {
    let out = parse_lossy(source);
    if out.diagnostics.is_empty() { Ok(out.file) } else { Err(out.diagnostics) }
}

/// A parsed dossier together with every diagnostic found.
///
/// **The AST is always present.** An agent that sees only diagnostics has to
/// guess what the rest of the file looked like; a partial AST lets it keep
/// verifying the functions that did parse, which is the difference between one
/// repair and a whole-file regeneration.
pub struct Parsed {
    pub file: File,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse, recovering from errors and never discarding the partial AST.
pub fn parse_lossy(source: &str) -> Parsed {
    // A bad character is a diagnostic, not a reason to throw away the token
    // stream: every line that did lex is still parsed and still verified.
    let (tokens, mut diagnostics) = lexer::lex(source);
    let mut p = Parser { toks: tokens, i: 0, errors: Vec::new() };
    let file = p.parse_file();
    diagnostics.extend(p.errors);
    diagnostics.sort_by(|a, b| (a.span.line, a.span.col).cmp(&(b.span.line, b.span.col)));
    Parsed { file, diagnostics }
}

struct Parser {
    toks: Vec<Spanned<Token>>,
    i: usize,
    /// Collected, never used to abort: a partial AST is more useful to the agent
    /// than a bare diagnostic, because the other functions stay verifiable.
    errors: Vec<Diagnostic>,
}

impl Parser {
    // -- cursor ------------------------------------------------------------

    fn peek(&self) -> &Token {
        &self.toks[self.i.min(self.toks.len() - 1)].token
    }

    fn span(&self) -> Span {
        self.toks[self.i.min(self.toks.len() - 1)].span
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.i.min(self.toks.len() - 1)].token.clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }

    fn at(&self, t: &Token) -> bool {
        std::mem::discriminant(self.peek()) == std::mem::discriminant(t)
    }

    fn eat(&mut self, t: Token) -> bool {
        if self.at(&t) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, t: Token, what: &str) -> bool {
        if self.eat(t) {
            true
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", what.to_string()),
                                               ("got", self.describe_peek())]);
            false
        }
    }

    fn describe_peek(&self) -> String {
        match self.peek() {
            Token::Ident(s) => s.clone(),
            Token::Upper(s) => s.clone(),
            Token::Reg(r) => format!("r{}", r),
            Token::Label(l) => format!("@{}", l),
            Token::Str(s) => format!("\"{}\"", s),
            Token::Int(n) => n.to_string(),
            Token::Newline => "newline".to_string(),
            Token::Eof => "eof".to_string(),
            other => format!("{:?}", other),
        }
    }

    fn err(&mut self, code_name: &'static str, ctx: &[(&str, String)]) {
        let span = self.span();
        let mut d = Diagnostic::new(Severity::Error, span, code_name, Vec::new());
        for (k, v) in ctx {
            d = d.with(k, v.clone());
        }
        self.errors.push(d);
    }

    /// Skip to the end of the current line. Used for recovery only.
    fn skip_line(&mut self) {
        while !matches!(self.peek(), Token::Newline | Token::Eof) {
            self.bump();
        }
        self.eat(Token::Newline);
    }

    /// A token that begins a declaration (`F`, `T`, `O`, `M`, `#…`) or a block
    /// label. Recovery must never step over one: that is how a single typo used
    /// to cost the agent a whole function.
    fn at_decl_boundary(&self) -> bool {
        matches!(
            self.peek(),
            Token::Func | Token::Test | Token::Migration | Token::Oracle
                | Token::Cap | Token::Secret | Token::Authority | Token::Ext
                | Token::Schema | Token::Why | Token::Mock | Token::Label(_)
                | Token::Eof
        ) || matches!(self.peek(), Token::Upper(_)) && self.peek_at_paren()
    }

    /// Skip the current line, stopping *before* a declaration boundary.
    fn skip_line_bounded(&mut self) {
        while !matches!(self.peek(), Token::Newline | Token::Eof) {
            if self.at_decl_boundary() {
                return;
            }
            self.bump();
        }
        self.eat(Token::Newline);
    }

    fn eat_newlines(&mut self) -> usize {
        let mut n = 0;
        while self.at(&Token::Newline) {
            self.bump();
            n += 1;
        }
        n
    }

    fn expect_nl(&mut self, what: &str) {
        if !self.eat(Token::Newline) {
            self.err(code::UNEXPECTED_TOKEN, &[("what", format!("newline after {}", what)),
                                               ("got", self.describe_peek())]);
            self.skip_line_bounded();
        }
    }

    fn take_ident(&mut self, what: &str) -> Option<String> {
        if let Token::Ident(s) = self.peek().clone() {
            self.bump();
            Some(s)
        } else if self.at(&Token::Unit) {
            self.bump();
            Some("unit".to_string())
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", what.to_string()),
                                               ("got", self.describe_peek())]);
            None
        }
    }

    fn take_upper(&mut self, what: &str) -> Option<String> {
        if let Token::Upper(s) = self.peek().clone() {
            self.bump();
            Some(s)
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", what.to_string()),
                                               ("got", self.describe_peek())]);
            None
        }
    }

    fn take_label(&mut self) -> Option<String> {
        if let Token::Label(l) = self.peek().clone() {
            self.bump();
            Some(l)
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "label".to_string()),
                                               ("got", self.describe_peek())]);
            None
        }
    }

    fn take_reg(&mut self) -> Option<Reg> {
        if let Token::Reg(r) = self.peek().clone() {
            self.bump();
            Some(Reg(r))
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "register".to_string()),
                                               ("got", self.describe_peek())]);
            None
        }
    }

    // -- file --------------------------------------------------------------

    fn parse_file(&mut self) -> File {
        let start = self.span();
        let mut file = File {
            caps: vec![],
            secrets: vec![],
            authorities: vec![],
            exts: vec![],
            schemas: vec![],
            functions: vec![],
            migrations: vec![],
            tests: vec![],
            oracles: vec![],
            span: start,
        };
        let mut pending_why: Option<Why> = None;

        loop {
            self.eat_newlines();
            match self.peek().clone() {
                Token::Eof => break,
                Token::Cap => {
                    pending_why = None;
                    self.parse_cap_into(&mut file.caps);
                }
                Token::Secret => {
                    pending_why = None;
                    file.secrets.push(self.parse_secret());
                }
                Token::Authority => {
                    pending_why = None;
                    file.authorities.push(self.parse_authority());
                }
                Token::Ext => {
                    pending_why = None;
                    file.exts.push(self.parse_ext());
                }
                Token::Schema => {
                    pending_why = None;
                    if let Some(s) = self.parse_schema() {
                        file.schemas.push(s);
                    }
                }
                Token::Why => pending_why = Some(self.parse_why()),
                Token::Func => file.functions.push(self.parse_function(pending_why.take())),
                Token::Test => file.tests.push(self.parse_test(pending_why.take())),
                Token::Migration => {
                    pending_why = None;
                    file.migrations.push(self.parse_migration());
                }
                Token::Oracle => {
                    pending_why = None;
                    file.oracles.push(self.parse_oracle());
                }
                Token::Upper(name) if matches!(self.peek_at_paren(), true) => {
                    // `NET_handler() -> i64` — a reserved-name violation the
                    // verifier must report, not a parse failure.
                    let f = self.parse_function_upper(name, pending_why.take());
                    file.functions.push(f);
                }
                Token::Mock => {
                    // A `#mock` outside any `T` block is `MOCK_IN_PROD` (§8.1).
                    let span = self.span();
                    self.errors.push(Diagnostic::new(
                        Severity::Error, span, code::MOCK_IN_PROD, vec![]));
                    self.skip_line();
                }
                other => {
                    self.err(code::UNEXPECTED_TOKEN, &[]);
                    let _ = other;
                    self.skip_line();
                }
            }
        }
        file.span = Span::new(0, 0, start.line, start.col);
        file
    }

    // -- directives --------------------------------------------------------

    /// A `#cap` line may declare several capabilities; each becomes its own
    /// [`Cap`] entry so the verifier checks them independently.
    fn parse_cap_into(&mut self, out: &mut Vec<Cap>) {
        self.bump(); // #cap
        loop {
            let span = self.span();
            let name = match self.peek().clone() {
                Token::Ident(n) => {
                    self.bump();
                    n
                }
                _ => {
                    self.err(code::UNEXPECTED_TOKEN, &[("what", "capability name".to_string())]);
                    break;
                }
            };
            let mut args = Vec::new();
            if self.eat(Token::LParen) {
                loop {
                    match self.peek().clone() {
                        Token::Str(v) => {
                            self.bump();
                            args.push(CapArg::Plain(v));
                        }
                        Token::Ident(k) => {
                            self.bump();
                            if self.eat(Token::Eq) {
                                if let Token::Str(v) = self.peek().clone() {
                                    self.bump();
                                    args.push(CapArg::Named { key: k, value: v });
                                } else {
                                    self.err(code::UNEXPECTED_TOKEN,
                                             &[("what", "string value".to_string())]);
                                    break;
                                }
                            } else {
                                args.push(CapArg::Plain(k));
                            }
                        }
                        _ => {
                            self.err(code::UNEXPECTED_TOKEN,
                                     &[("what", "capability argument".to_string())]);
                            break;
                        }
                    }
                    if !self.eat(Token::Comma) {
                        break;
                    }
                }
                self.expect(Token::RParen, "closing ) of #cap");
            }
            out.push(Cap { name, args, span });
            if !self.eat(Token::Comma) {
                break;
            }
        }
        self.expect_nl("#cap");
    }

    fn parse_secret(&mut self) -> SecretDecl {
        let span = self.span();
        self.bump();
        let name = self.take_upper("secret name").unwrap_or_default();
        self.expect_nl("#secret");
        SecretDecl { name, span }
    }

    fn parse_authority(&mut self) -> AuthorityDecl {
        let span = self.span();
        self.bump();
        let function = self.take_ident("minting function").unwrap_or_default();
        if self.at(&Token::Mints)
            || matches!(self.peek(), Token::Ident(s) if s == "mints")
        {
            self.bump();
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "mints".to_string())]);
        }
        let role = self.take_upper("minted role").unwrap_or_default();
        self.expect_nl("#authority");
        AuthorityDecl { function, role, span }
    }

    fn parse_ext(&mut self) -> ExtDecl {
        let span = self.span();
        self.bump();
        let kind = match self.peek().clone() {
            Token::Ident(k) if k == "wasm" => ExtKind::Wasm,
            Token::Ident(k) if k == "c" => ExtKind::C,
            Token::Ident(k) if k == "ipc" => ExtKind::Ipc,
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "ext kind (wasm|c|ipc)".to_string())]);
                ExtKind::Wasm
            }
        };
        self.bump_if_ext_kind();
        let name = self.take_ident("external name").unwrap_or_default();
        let params = self.parse_params_paren();
        self.expect(Token::Arrow, "-> in #ext");
        let ret = self.parse_type();
        let effects = self.parse_effect_list();
        let path = if let Token::Str(s) = self.peek().clone() {
            self.bump();
            s
        } else {
            String::new()
        };
        self.expect_nl("#ext");
        ExtDecl { kind, name, params, ret, effects, target: path, span }
    }

    fn bump_if_ext_kind(&mut self) {
        if matches!(self.peek(), Token::Ident(k) if k == "wasm" || k == "c" || k == "ipc") {
            self.bump();
        }
    }

    fn parse_schema(&mut self) -> Option<Schema> {
        let span = self.span();
        self.bump(); // #schema
        let persist = self.eat(Token::Persist);
        // A non-uppercase name is a verifier error (RESERVED_NAME / naming rule),
        // not a reason to abandon the schema: the body is still parsed so the
        // fields and everything after the closing brace stay in the AST.
        let name = match self.peek().clone() {
            Token::Upper(n) => {
                self.bump();
                n
            }
            Token::Ident(n) => {
                self.err(code::RESERVED_NAME, &[("name", n.clone())]);
                self.bump();
                n
            }
            _ => {
                self.skip_line_bounded();
                return None;
            }
        };
        if name.chars().count() < 2 {
            let s = self.span();
            self.errors.push(
                Diagnostic::new(Severity::Error, s, code::SCHEMA_NAME_SHORT,
                                vec![("name".to_string(), name.clone())])
                    .with("hint", "a #schema name must be at least two characters"),
            );
        }
        self.expect(Token::LBrace, "{ after schema name");
        self.eat_newlines();
        let mut fields = Vec::new();
        let mut guard = 0usize;
        while !self.at(&Token::RBrace) && !self.at(&Token::Eof) {
            self.eat_newlines();
            if self.at(&Token::RBrace) || self.at(&Token::Eof) {
                break;
            }
            let before = self.i;
            let fname = self.take_ident("field name").unwrap_or_default();
            self.expect(Token::Colon, ": after schema field");
            let ty = self.parse_type();
            fields.push((fname, ty));
            self.eat_newlines();
            if self.i == before {
                // No token consumed: resync to the next newline or brace, then
                // step over exactly one token so this loop always terminates.
                self.skip_line_bounded();
                if self.i == before && !self.at(&Token::Eof) {
                    self.bump();
                }
            }
            // Absolute ceiling: no dossier has more fields than tokens.
            guard += 1;
            if guard > self.toks.len() {
                break;
            }
        }
        self.expect(Token::RBrace, "closing } of #schema");
        self.eat_newlines();
        Some(Schema { name, persist, fields, span })
    }

    fn parse_why(&mut self) -> Why {
        let span = self.span();
        self.bump();
        let text = if let Token::Str(s) = self.peek().clone() {
            self.bump();
            s
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "#why string".to_string())]);
            String::new()
        };
        if text.chars().count() > 120 {
            self.errors.push(Diagnostic::new(Severity::Error, span, code::WHY_TOO_LONG, vec![]));
        }
        self.expect_nl("#why");
        Why { text, span }
    }

    // -- functions ---------------------------------------------------------

    fn peek_at_paren(&self) -> bool {
        let n = self.toks.len();
        let j = self.i + 1;
        if j >= n {
            return false;
        }
        matches!(self.toks[j].token, Token::LParen)
    }

    fn parse_function_upper(&mut self, name: String, why: Option<Why>) -> Function {
        let span = self.span();
        self.bump(); // the upper-cased name
        let params = self.parse_params_paren();
        self.expect(Token::Arrow, "-> in function signature");
        let ret = self.parse_type();
        let effects = self.parse_effect_list();
        self.expect_nl("function signature");
        let blocks = self.parse_blocks();
        Function { name, params, ret, effects, why, blocks, span }
    }

    fn parse_function(&mut self, why: Option<Why>) -> Function {
        let span = self.span();
        self.bump(); // F
        let name = self.take_ident("function name").unwrap_or_default();
        let params = self.parse_params_paren();
        self.expect(Token::Arrow, "-> in function signature");
        let ret = self.parse_type();
        let effects = self.parse_effect_list();
        self.expect_nl("function signature");
        let blocks = self.parse_blocks();
        Function { name, params, ret, effects, why, blocks, span }
    }

    fn parse_params_paren(&mut self) -> Vec<(Reg, Type)> {
        let mut params = Vec::new();
        if !self.eat(Token::LParen) {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "( of parameter list".to_string())]);
            return params;
        }
        if self.eat(Token::RParen) {
            return params;
        }
        loop {
            let reg = self.take_reg().unwrap_or(Reg(0));
            self.expect(Token::Colon, ": after parameter register");
            let ty = self.parse_type();
            params.push((reg, ty));
            if !self.eat(Token::Comma) {
                break;
            }
        }
        self.expect(Token::RParen, ") of parameter list");
        params
    }

    fn parse_effect_list(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.eat(Token::Bang) {
            return out;
        }
        loop {
            match self.peek().clone() {
                Token::Ident(e) => {
                    self.bump();
                    out.push(e);
                }
                _ => {
                    self.err(code::UNEXPECTED_TOKEN, &[("what", "effect name".to_string())]);
                    break;
                }
            }
            if !self.eat(Token::Comma) {
                break;
            }
        }
        out
    }

    fn parse_blocks(&mut self) -> Vec<Block> {
        let mut blocks = Vec::new();
        loop {
            self.eat_newlines();
            if !matches!(self.peek(), Token::Label(_)) {
                break;
            }
            blocks.push(self.parse_block());
        }
        blocks
    }

    fn parse_block(&mut self) -> Block {
        let span = self.span();
        let label = self.take_label().unwrap_or_default();
        let mut params = Vec::new();
        if self.at(&Token::LParen) {
            params = self.parse_params_paren();
        }
        // Optional termination measure on the header (§30.6).
        let mut decreases = None;
        if matches!(self.peek(), Token::Ident(w) if w == "decreases") {
            self.bump();
            let (op, args) = self.parse_op_expr().unwrap_or((Opcode::Unknown("decreases".into()), vec![]));
            decreases = Some((op, args));
        }
        self.expect_nl("block label");
        let mut instructions = Vec::new();

        loop {
            self.eat_newlines();
            match self.peek().clone() {
                Token::Eof | Token::Label(_) => break,
                _ => {}
            }
            if self.at_decl_boundary() {
                // A declaration header in block position ends this block. It is
                // reported below as a missing terminator, never absorbed into
                // this function's body.
                break;
            }
            if self.at_terminator() {
                break;
            }
            if self.at(&Token::Mock) {
                let span = self.span();
                self.errors.push(Diagnostic::new(
                    Severity::Error, span, code::MOCK_IN_PROD, vec![]));
                self.skip_line();
                continue;
            }
            let before = self.i;
            if let Some(inst) = self.parse_instruction() {
                instructions.push(inst);
            }
            if self.i == before {
                // No progress: recover to the next line.
                self.skip_line();
            }
        }

        let terminator = self.parse_terminator();
        Block {
            label,
            params,
            instructions,
            terminator,
            decreases,
            span,
        }
    }

    fn at_terminator(&self) -> bool {
        matches!(
            self.peek(),
            Token::Ret | Token::Jmp | Token::Br | Token::Trap
        )
    }

    fn parse_terminator(&mut self) -> Terminator {
        match self.peek().clone() {
            Token::Ret => {
                self.bump();
                let a = self.parse_atom();
                self.expect_nl("ret");
                Terminator::Ret(a)
            }
            Token::Jmp => {
                self.bump();
                let t = self.parse_jump_target();
                self.expect_nl("jmp");
                Terminator::Jmp(t)
            }
            Token::Br => {
                self.bump();
                let cond = self.parse_atom();
                let t = self.parse_jump_target();
                let f = self.parse_jump_target();
                self.expect_nl("br");
                match cond {
                    Some(c) => Terminator::Br(c, t, f),
                    None => Terminator::Br(Atom::Bool(false), t, f),
                }
            }
            Token::Trap => {
                self.bump();
                if let Token::Str(s) = self.peek().clone() {
                    self.bump();
                    self.expect_nl("trap");
                    Terminator::Trap(s)
                } else {
                    self.err(code::UNEXPECTED_TOKEN, &[("what", "trap message".to_string())]);
                    self.skip_line();
                    Terminator::Trap(String::new())
                }
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "terminator (ret/jmp/br/trap)".to_string())]);
                // Do not skip: the next block label is not ours to consume.
                Terminator::Ret(None)
            }
        }
    }

    fn parse_jump_target(&mut self) -> JumpTarget {
        let label = self.take_label().unwrap_or_default();
        let mut args = Vec::new();
        if self.eat(Token::LParen) {
            if !self.at(&Token::RParen) {
                loop {
                    if let Some(a) = self.parse_atom() {
                        args.push(a);
                    }
                    if !self.eat(Token::Comma) {
                        break;
                    }
                }
            }
            self.expect(Token::RParen, ") of jump arguments");
        }
        JumpTarget { label, args }
    }

    // -- instructions ------------------------------------------------------

    fn parse_instruction(&mut self) -> Option<Instruction> {
        let span = self.span();
        // Target
        let target = match self.peek().clone() {
            Token::Reg(r) => {
                self.bump();
                Some(Reg(r))
            }
            Token::Underscore => {
                self.bump();
                None
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "assignment target".to_string())]);
                return None;
            }
        };
        // Optional annotation (§16.1.1).
        let ty = if self.eat(Token::Colon) {
            Some(self.parse_type())
        } else {
            None
        };
        if !self.expect(Token::Eq, "=") {
            self.skip_line();
            return None;
        }
        match self.parse_op_expr() {
            Some((op, args)) => {
                self.expect_nl("instruction");
                Some(Instruction { target, ty, op, args, span })
            }
            None => {
                // Half-consumed instruction: finish the line so the leftover
                // `@label` cannot be mistaken for a new block.
                self.skip_line_bounded();
                None
            }
        }
    }

    fn parse_op_expr(&mut self) -> Option<(Opcode, Vec<Atom>)> {
        match self.peek().clone() {
            Token::Call => {
                self.bump();
                let name = self.take_ident("callee").unwrap_or_default();
                let args = self.parse_call_args();
                Some((Opcode::Call(name), args))
            }
            Token::ExtCall => {
                self.bump();
                let name = self.take_ident("external name").unwrap_or_default();
                let args = self.parse_call_args();
                Some((Opcode::ExtCall(name), args))
            }
            Token::Spawn => {
                self.bump();
                let name = self.take_ident("spawned function").unwrap_or_default();
                let args = self.parse_call_args();
                Some((Opcode::Spawn(name), args))
            }
            Token::Try => {
                self.bump();
                let reg = self.take_reg()?;
                let mut args = vec![Atom::Reg(reg)];
                args.extend(self.parse_label_target());
                Some((Opcode::Try, args))
            }
            Token::Need => {
                self.bump();
                let reg = self.take_reg()?;
                let mut args = vec![Atom::Reg(reg)];
                args.extend(self.parse_label_target());
                Some((Opcode::Need, args))
            }
            Token::Join => {
                self.bump();
                let mut regs = Vec::new();
                while let Token::Reg(r) = self.peek().clone() {
                    self.bump();
                    regs.push(Atom::Reg(Reg(r)));
                }
                Some((Opcode::Join, regs))
            }
            Token::Ask => {
                self.bump();
                let mut args = Vec::new();
                if let Token::Str(s) = self.peek().clone() {
                    self.bump();
                    args.push(Atom::Str(s));
                }
                if self.eat(Token::LBracket) {
                    loop {
                        if let Token::Str(s) = self.peek().clone() {
                            self.bump();
                            args.push(Atom::Str(s));
                        }
                        if !self.eat(Token::Comma) {
                            break;
                        }
                    }
                    self.expect(Token::RBracket, "] of ask options");
                }
                Some((Opcode::Ask, args))
            }
            Token::Gate => {
                self.bump();
                let mut args = Vec::new();
                if let Token::Str(s) = self.peek().clone() {
                    self.bump();
                    args.push(Atom::Str(s));
                }
                if let Some(a) = self.parse_atom() {
                    args.push(a);
                }
                Some((Opcode::Gate, args))
            }
            Token::Emit => {
                self.bump();
                let mut args = Vec::new();
                // `emit warn r10` — the level is a bare word, kept as a string.
                if let Token::Ident(level) = self.peek().clone() {
                    self.bump();
                    args.push(Atom::Str(level));
                }
                if let Some(a) = self.parse_atom() {
                    args.push(a);
                }
                Some((Opcode::Emit, args))
            }
            Token::Reg(r) => {
                self.bump();
                Some((Opcode::Move, vec![Atom::Reg(Reg(r))]))
            }
            Token::Ident(name) => {
                self.bump();
                self.parse_named_op(name)
            }
            Token::True | Token::False | Token::Unit | Token::Int(_) | Token::Float(_)
            | Token::Str(_) => {
                // A bare literal as an OpExpr is legal (§16.1) but produces no
                // opcode; model it as `move` onto the target.
                let a = self.parse_atom()?;
                Some((Opcode::Move, vec![a]))
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "opcode or literal".to_string())]);
                None
            }
        }
    }

    /// `@label` plus an optional argument list: the target of `try` / `need`.
    fn parse_label_target(&mut self) -> Vec<Atom> {
        let mut args = Vec::new();
        let label = self.take_label().unwrap_or_default();
        args.push(Atom::Label(label));
        if self.eat(Token::LParen) {
            if !self.at(&Token::RParen) {
                loop {
                    if let Some(a) = self.parse_atom() {
                        args.push(a);
                    }
                    if !self.eat(Token::Comma) {
                        break;
                    }
                }
            }
            self.expect(Token::RParen, ") of target arguments");
        }
        args
    }

    fn parse_call_args(&mut self) -> Vec<Atom> {
        let mut args = Vec::new();
        if !self.eat(Token::LParen) {
            return args;
        }
        if self.eat(Token::RParen) {
            return args;
        }
        loop {
            if let Some(a) = self.parse_atom() {
                args.push(a);
            }
            if !self.eat(Token::Comma) {
                break;
            }
        }
        self.expect(Token::RParen, ") of call arguments");
        args
    }

    /// `field`/`json.parse` carry their string argument in the opcode variant;
    /// `new` carries its schema name. Everything else keeps positional atoms.
    fn parse_named_op(&mut self, name: String) -> Option<(Opcode, Vec<Atom>)> {
        if name == "new" {
            let schema = self.take_upper("schema name after new").unwrap_or_default();
            let mut args = Vec::new();
            if self.eat(Token::LBrace) {
                loop {
                    self.eat_newlines();
                    if self.at(&Token::RBrace) {
                        break;
                    }
                    let field = self.take_ident("field name").unwrap_or_default();
                    self.expect(Token::Colon, ": in new { }");
                    if let Some(a) = self.parse_atom() {
                        args.push(Atom::Str(field));
                        args.push(a);
                    }
                    if !self.eat(Token::Comma) {
                        break;
                    }
                }
                self.expect(Token::RBrace, "} of new { }");
            }
            return Some((Opcode::New(schema), args));
        }
        let op = map_opcode(&name);
        match op {
            Some(Opcode::Field(_)) | Some(Opcode::JsonParse(_)) => {
                let atoms = self.parse_atoms_until_eol();
                let mut name_arg = String::new();
                let mut args = Vec::new();
                for a in atoms {
                    match a {
                        Atom::Str(s) => name_arg = s,
                        other => args.push(other),
                    }
                }
                let op = if matches!(op, Some(Opcode::Field(_))) {
                    Opcode::Field(name_arg)
                } else {
                    Opcode::JsonParse(name_arg)
                };
                Some((op, args))
            }
            Some(o) => {
                let args = self.parse_atoms_until_eol();
                Some((o, args))
            }
            None => {
                // Parsed, but not validated: `cia-verify` raises UNKNOWN_OPCODE.
                // Keeping it out of the parser means one stray spelling does not
                // cost the agent every other diagnostic in the file.
                let args = self.parse_atoms_until_eol();
                Some((Opcode::Unknown(name), args))
            }
        }
    }

    fn parse_atoms_until_eol(&mut self) -> Vec<Atom> {
        let mut args = Vec::new();
        while !matches!(self.peek(), Token::Newline | Token::Eof) {
            if self.at(&Token::LParen) {
                self.bump();
                loop {
                    if let Some(a) = self.parse_atom() {
                        args.push(a);
                    }
                    if !self.eat(Token::Comma) {
                        break;
                    }
                }
                self.expect(Token::RParen, ") of argument list");
                continue;
            }
            match self.parse_atom() {
                Some(a) => args.push(a),
                None => break,
            }
        }
        args
    }

    fn parse_atom(&mut self) -> Option<Atom> {
        match self.peek().clone() {
            Token::Reg(r) => {
                self.bump();
                Some(Atom::Reg(Reg(r)))
            }
            Token::Int(n) => {
                self.bump();
                Some(Atom::Int(n))
            }
            Token::Float(f) => {
                self.bump();
                Some(Atom::Float(f))
            }
            Token::Str(s) => {
                self.bump();
                if self.eat(Token::Eq) {
                    let tail = match self.parse_atom() {
                        Some(Atom::Int(n)) => n.to_string(),
                        Some(Atom::Str(v)) => v,
                        Some(Atom::Bool(b)) => b.to_string(),
                        _ => String::new(),
                    };
                    return Some(Atom::Str(format!("{}={}", s, tail)));
                }
                Some(Atom::Str(s))
            }
            Token::True => {
                self.bump();
                Some(Atom::Bool(true))
            }
            Token::False => {
                self.bump();
                Some(Atom::Bool(false))
            }
            Token::Unit => {
                self.bump();
                Some(Atom::Unit)
            }
            Token::Label(l) => {
                self.bump();
                Some(Atom::Label(l))
            }
            Token::Upper(u) => {
                self.bump();
                Some(Atom::Str(u))
            }
            Token::Ident(i) => {
                self.bump();
                Some(Atom::Str(i))
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "atom".to_string()),
                                                   ("got", self.describe_peek())]);
                None
            }
        }
    }

    // -- types -------------------------------------------------------------

    fn parse_type(&mut self) -> Type {
        // `unit` is a lexer keyword; treat it as the type it spells.
        if self.at(&Token::Unit) {
            self.bump();
            return Type::Unit;
        }
        match self.peek().clone() {
            Token::Ident(name) => {
                self.bump();
                match name.as_str() {
                    "i64" => Type::I64,
                    "f64" => Type::F64,
                    "bool" => Type::Bool,
                    "str" => Type::Str,
                    "bytes" => Type::Bytes,
                    "unit" => Type::Unit,
                    "ctx" => Type::Ctx,
                    "obj" => Type::Obj,
                    "arr" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Arr(Box::new(inner))
                    }
                    "opt" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Opt(Box::new(inner))
                    }
                    "stream" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Stream(Box::new(inner))
                    }
                    "chunk" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Chunk(Box::new(inner))
                    }
                    "future" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Future(Box::new(inner))
                    }
                    "task" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Task(Box::new(inner))
                    }
                    "tainted" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Tainted(Box::new(inner))
                    }
                    "secret" => {
                        self.expect(Token::Lt, "<");
                        let inner = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Secret(Box::new(inner))
                    }
                    "res" => {
                        self.expect(Token::Lt, "<");
                        let ok = self.parse_type();
                        self.expect(Token::Comma, ",");
                        let err = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Res(Box::new(ok), Box::new(err))
                    }
                    "map" => {
                        self.expect(Token::Lt, "<");
                        let k = self.parse_type();
                        self.expect(Token::Comma, ",");
                        let v = self.parse_type();
                        self.expect(Token::Gt, ">");
                        Type::Map(Box::new(k), Box::new(v))
                    }
                    "auth" => {
                        self.expect(Token::Lt, "<");
                        let role = self.take_upper("role in auth<Role>").unwrap_or_default();
                        self.expect(Token::Gt, ">");
                        Type::Auth(role)
                    }
                    other => {
                        self.err(code::UNKNOWN_TYPE, &[("type", other.to_string())]);
                        Type::Unit
                    }
                }
            }
            Token::Upper(name) => {
                self.bump();
                Type::Schema(name)
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "type".to_string()),
                                                   ("got", self.describe_peek())]);
                // Do NOT bump: the token may be a newline or `}`. Consuming it
                // used to make the parser eat the next declaration.
                Type::Unit
            }
        }
    }

    // -- tests -------------------------------------------------------------

    fn parse_test(&mut self, why: Option<Why>) -> TestBlock {
        let span = self.span();
        self.bump(); // T
        let name = self.take_ident("test name").unwrap_or_default();
        let mut flags = Vec::new();
        loop {
            match self.peek().clone() {
                Token::Sec => {
                    self.bump();
                    flags.push("sec".to_string());
                }
                Token::ExpectFail => {
                    self.bump();
                    flags.push("expect_fail".to_string());
                }
                Token::NoMutate => {
                    self.bump();
                    flags.push("no_mutate".to_string());
                }
                _ => break,
            }
        }
        self.expect_nl("test header");
        let mut mocks = Vec::new();
        loop {
            self.eat_newlines();
            if self.at(&Token::Mock) {
                mocks.push(self.parse_mock());
            } else {
                break;
            }
        }
        let blocks = self.parse_blocks();
        TestBlock { name, flags, why, mocks, blocks, span }
    }

    fn parse_mock(&mut self) -> Mock {
        let span = self.span();
        self.bump(); // #mock
        let mut target = String::new();
        let mut bound_regs = Vec::new();
        // Opcode-or-keyword target.
        match self.peek().clone() {
            Token::Ident(op) => {
                self.bump();
                target = op;
            }
            Token::ExtCall => {
                self.bump();
                target = "ext.call".to_string();
                if let Some(n) = self.take_ident("external name") {
                    target = format!("ext.call {}", n);
                }
            }
            Token::Gate => {
                self.bump();
                target = "gate".to_string();
            }
            _ => {
                self.err(code::UNEXPECTED_TOKEN, &[("what", "mock target".to_string())]);
            }
        }
        // Filter atoms, then optional bound registers before `->`.
        loop {
            if self.at(&Token::Arrow) || self.at(&Token::Newline) {
                break;
            }
            match self.peek().clone() {
                Token::Reg(r) => {
                    self.bump();
                    bound_regs.push(Reg(r));
                }
                Token::Str(s) => {
                    self.bump();
                    if self.eat(Token::Eq) {
                        let tail = match self.parse_atom() {
                            Some(Atom::Int(n)) => n.to_string(),
                            Some(Atom::Str(v)) => v,
                            _ => String::new(),
                        };
                        target = format!("{} \"{}\"={}", target, s, tail);
                    } else {
                        target = format!("{} \"{}\"", target, s);
                    }
                }
                Token::Int(n) => {
                    self.bump();
                    target = format!("{} {}", target, n);
                }
                Token::Ident(i) => {
                    self.bump();
                    target = format!("{} {}", target, i);
                }
                _ => break,
            }
        }
        self.expect(Token::Arrow, "-> in #mock");
        let body = match self.peek().clone() {
            Token::Ident(op) if !self.peek_after_ident_is_lparen() => {
                // Lambda body: a pure OpExpr (`sub r13 16`).
                self.bump();
                let code = map_opcode(&op).unwrap_or(Opcode::Unknown(op));
                let args = self.parse_atoms_until_eol();
                MockBody::Lambda(code, args)
            }
            _ => match self.parse_mock_value() {
                Some(v) => v,
                None => MockBody::Literal(Atom::Unit),
            },
        };
        self.expect_nl("#mock");
        Mock { target, bound_regs, body, span }
    }

    fn peek_after_ident_is_lparen(&self) -> bool {
        matches!(self.peek(), Token::Ident(_))
            && matches!(self.toks.get(self.i + 1).map(|s| &s.token), Some(Token::LParen))
    }

    /// A `#mock` body value: a literal, or a constructor expression such as
    /// `some(StoredPrice { price_cents: 1000 })` or `new Quote { … }`.
    /// Kept as a flat `(opcode, args)` lambda so the mock runner does not need
    /// a second value representation (§16.5).
    fn parse_mock_value(&mut self) -> Option<MockBody> {
        match self.peek().clone() {
            Token::Ident(op) if self.peek_after_ident_is_lparen() => {
                self.bump();
                let code = map_opcode(&op).unwrap_or(Opcode::Unknown(op));
                let mut args = Vec::new();
                self.expect(Token::LParen, "( of mock constructor");
                if !self.at(&Token::RParen) {
                    loop {
                        match self.peek().clone() {
                            Token::Upper(schema) => {
                                self.bump();
                                if self.at(&Token::LBrace) {
                                    self.bump();
                                    loop {
                                        self.eat_newlines();
                                        if self.at(&Token::RBrace) {
                                            break;
                                        }
                                        let field = self.take_ident("field").unwrap_or_default();
                                        self.expect(Token::Colon, ": in constructor");
                                        if let Some(a) = self.parse_atom() {
                                            args.push(Atom::Str(field));
                                            args.push(a);
                                        }
                                        if !self.eat(Token::Comma) {
                                            break;
                                        }
                                    }
                                    self.expect(Token::RBrace, "} of constructor");
                                }
                                args.push(Atom::Str(schema));
                            }
                            _ => {
                                if let Some(a) = self.parse_atom() {
                                    args.push(a);
                                }
                            }
                        }
                        if !self.eat(Token::Comma) {
                            break;
                        }
                    }
                }
                self.expect(Token::RParen, ") of mock constructor");
                Some(MockBody::Lambda(code, args))
            }
            Token::Upper(schema) => {
                self.bump();
                let mut args = vec![Atom::Str(schema)];
                if self.eat(Token::LBrace) {
                    loop {
                        self.eat_newlines();
                        if self.at(&Token::RBrace) {
                            break;
                        }
                        let field = self.take_ident("field").unwrap_or_default();
                        self.expect(Token::Colon, ": in constructor");
                        // `body: taint "..."` — a wrapper call in value position.
                        if matches!(self.peek(), Token::Ident(_))
                            && !matches!(self.toks.get(self.i + 1).map(|s| &s.token),
                                         Some(Token::Comma) | Some(Token::RBrace))
                        {
                            let wrapper = self.take_ident("wrapper").unwrap_or_default();
                            let _ = wrapper;
                        }
                        if let Some(a) = self.parse_atom() {
                            args.push(Atom::Str(field));
                            args.push(a);
                        }
                        if !self.eat(Token::Comma) {
                            break;
                        }
                    }
                    self.expect(Token::RBrace, "} of constructor");
                }
                Some(MockBody::Lambda(Opcode::New(String::new()), args))
            }
            _ => self.parse_atom().map(MockBody::Literal),
        }
    }

    // -- migrations --------------------------------------------------------

    fn parse_migration(&mut self) -> Migration {
        let span = self.span();
        self.bump(); // M
        let name = self.take_ident("migration name").unwrap_or_default();
        let from = self.take_int_after("from");
        let to = self.take_int_after("to");
        self.expect_nl("migration header");
        self.eat_newlines();
        if self.at(&Token::Up) {
            self.bump();
            self.expect_nl("up");
        }
        let up = self.parse_blocks();
        self.eat_newlines();
        if self.at(&Token::Down) {
            self.bump();
            self.expect_nl("down");
        }
        let down = self.parse_blocks();
        Migration { name, from, to, up, down, span }
    }

    fn take_int_after(&mut self, word: &str) -> i64 {
        let ok = match (word, self.peek()) {
            ("from", Token::From) | ("to", Token::To) => true,
            (_, Token::Ident(s)) if s == word => true,
            _ => false,
        };
        if ok {
            self.bump();
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", word.to_string())]);
        }
        if let Token::Int(n) = self.peek().clone() {
            self.bump();
            n
        } else {
            self.err(code::UNEXPECTED_TOKEN, &[("what", "integer".to_string())]);
            0
        }
    }

    // -- oracles -----------------------------------------------------------

    fn parse_oracle(&mut self) -> Oracle {
        let span = self.span();
        self.bump(); // O
        let name = self.take_ident("oracle name").unwrap_or_default();
        let mut flags = Vec::new();
        if self.eat(Token::Sec) {
            flags.push("sec".to_string());
        }
        self.expect_nl("oracle header");
        let mut rows = Vec::new();
        let mut desc = None;
        let mut invariants = Vec::new();
        loop {
            self.eat_newlines();
            match self.peek().clone() {
                Token::In => {
                    self.bump();
                    let kv = self.parse_kv_list();
                    if kv.is_empty() {
                        self.err(code::UNEXPECTED_TOKEN, &[("what", "#in key=value pairs".to_string())]);
                    }
                    rows.push(OracleRow::In(kv));
                    self.expect_nl("#in");
                }
                Token::Out => {
                    self.bump();
                    let a = self.parse_atom().unwrap_or(Atom::Unit);
                    rows.push(OracleRow::Out(a));
                    self.expect_nl("#out");
                }
                Token::ErrRow => {
                    self.bump();
                    match self.peek().clone() {
                        Token::Str(s) => {
                            self.bump();
                            rows.push(OracleRow::Err(s));
                        }
                        _ => self.err(code::UNEXPECTED_TOKEN, &[("what", "#err message".to_string())]),
                    }
                    self.expect_nl("#err");
                }
                Token::Desc => {
                    self.bump();
                    if let Token::Str(s) = self.peek().clone() {
                        self.bump();
                        desc = Some(s);
                    }
                    self.expect_nl("#desc");
                }
                Token::Invariant => {
                    self.bump();
                    if let Token::Str(s) = self.peek().clone() {
                        self.bump();
                        invariants.push(s);
                    }
                    self.expect_nl("#invariant");
                }
                _ => break,
            }
        }
        Oracle {
            name,
            flags,
            desc,
            rows,
            invariants,
            cap_ceiling: vec![],
            span,
        }
    }

    fn parse_kv_list(&mut self) -> Vec<(String, Atom)> {
        let mut out = Vec::new();
        loop {
            let key = match self.peek().clone() {
                Token::Ident(k) => {
                    self.bump();
                    k
                }
                _ => break,
            };
            if !self.eat(Token::Eq) {
                out.push((key, Atom::Unit));
                break;
            }
            match self.parse_atom() {
                Some(a) => out.push((key, a)),
                None => break,
            }
            if !self.eat(Token::Comma) {
                break;
            }
        }
        out
    }
}

/// Map an opcode spelling to its variant (§16.2).
fn map_opcode(name: &str) -> Option<Opcode> {
    Some(match name {
        "add" => Opcode::Add,
        "sub" => Opcode::Sub,
        "mul" => Opcode::Mul,
        "div" => Opcode::Div,
        "mod" => Opcode::Mod,
        "eq" => Opcode::Eq,
        "ne" => Opcode::Ne,
        "lt" => Opcode::Lt,
        "le" => Opcode::Le,
        "gt" => Opcode::Gt,
        "ge" => Opcode::Ge,
        "and" => Opcode::And,
        "or" => Opcode::Or,
        "xor" => Opcode::Xor,
        "not" => Opcode::Not,
        "cast.i64" => Opcode::CastI64,
        "cast.f64" => Opcode::CastF64,
        "cast.str" => Opcode::CastStr,
        "ok" => Opcode::Ok,
        "err" => Opcode::Err,
        "some" => Opcode::Some,
        "none" => Opcode::None,
        "validate" => Opcode::Validate,
        "auth.mint" => Opcode::AuthMint,
        "len" => Opcode::Len,
        "arr.new" => Opcode::ArrNew,
        "arr.push" => Opcode::ArrPush,
        "arr.get" => Opcode::ArrGet,
        "map.new" => Opcode::MapNew,
        "map.get" => Opcode::MapGet,
        "map.set" => Opcode::MapSet,
        "field" => Opcode::Field(String::new()),
        "json.parse" => Opcode::JsonParse(String::new()),
        "json.dump" => Opcode::JsonDump,
        "json.query" => Opcode::JsonQuery,
        "str.fmt" => Opcode::StrFmt,
        "str.split" => Opcode::StrSplit,
        "str.match" => Opcode::StrMatch,
        "move" => Opcode::Move,
        "net.get" => Opcode::NetGet,
        "net.post" => Opcode::NetPost,
        "net.req" => Opcode::NetReq,
        "fs.read" => Opcode::FsRead,
        "fs.write" => Opcode::FsWrite,
        "fs.list" => Opcode::FsList,
        "fs.exists" => Opcode::FsExists,
        "db.query" => Opcode::DbQuery,
        "db.exec" => Opcode::DbExec,
        "sys.secret" => Opcode::SysSecret,
        "sys.env" => Opcode::SysEnv,
        "sys.time" => Opcode::SysTime,
        "sys.exit" => Opcode::SysExit,
        "sys.sleep" => Opcode::SysSleep,
        "llm.call" => Opcode::LlmCall,
        "ui.box" => Opcode::UiBox,
        "ui.text" => Opcode::UiText,
        "ui.input" => Opcode::UiInput,
        "ui.btn" => Opcode::UiBtn,
        "ui.bind" => Opcode::UiBind,
        "assert.eq" => Opcode::AssertEq,
        "assert.ne" => Opcode::AssertNe,
        "assert.lt" => Opcode::AssertLt,
        "assert.gt" => Opcode::AssertGt,
        _ => return None,
    })
}

/// Convenience: the block id of a parsed label (kept for the verifier).
pub fn block_id(label: &str) -> BlockId {
    BlockId(label.to_string())
}
