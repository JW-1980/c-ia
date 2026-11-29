//! Single-pass lexer — produces a flat token stream (§27.2).
//!
//! No macros. The cursor tracks byte offset, line, and column. Every
//! keyword is matched by a small helper so there is exactly one place
//! where each is spelled. Reserved type keywords are emitted as plain
//! `Ident`s; the parser resolves them in type position.

use crate::diag::Diagnostic;
use crate::span::Span;
use crate::types::code;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Directives
    Cap, Secret, Authority, Ext, Schema, Mock, Why,
    Sec, ExpectFail, NoMutate, Desc, In, Out, ErrRow, Invariant,
    Persist,
    // Single-letter declarations
    Func, Test, Migration, Oracle,
    // Migration keywords
    Mints, From, To, Up, Down,
    // Control words
    Call, ExtCall, Try, Need, Spawn, Join, Ask, Gate, Emit, Ret, Jmp, Br, Trap,
    True, False, Unit,
    // Identifiers and literals
    Ident(String),
    Upper(String),
    Reg(u32),
    Label(String),
    Int(i64),
    Float(f64),
    Str(String),
    // Operators and delimiters
    Arrow, Colon, Comma, LParen, RParen, LBracket, RBracket, LBrace, RBrace,
    Lt, Gt, Eq, Bang, Dot, Slash, Underscore,
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Spanned<T> {
    pub token: T,
    pub span: Span,
}

struct Cursor<'a> {
    src: &'a str,
    bytes: &'a [u8],
    i: usize,
    line: u32,
    col: u32,
}

impl<'a> Cursor<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, bytes: src.as_bytes(), i: 0, line: 1, col: 1 }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.i).copied()
    }

    fn peek_at(&self, off: usize) -> Option<u8> {
        self.bytes.get(self.i + off).copied()
    }

    fn starts_with(&self, s: &str) -> bool {
        self.src[self.i..].starts_with(s)
    }

    fn bump(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.i += 1;
        if b == b'\n' { self.line += 1; self.col = 1; } else { self.col += 1; }
        Some(b)
    }

    fn span_here(&self) -> (u32, u32) {
        (self.line, self.col)
    }

    fn advance(&mut self, n: usize) {
        for _ in 0..n { self.bump(); }
    }

    fn word(&self) -> &'a str {
        let mut j = self.i;
        while j < self.bytes.len() && (self.bytes[j].is_ascii_alphanumeric() || self.bytes[j] == b'_') {
            j += 1;
        }
        &self.src[self.i..j]
    }

    fn word_with_dots(&self) -> &'a str {
        let mut j = self.i;
        while j < self.bytes.len() && (self.bytes[j].is_ascii_alphanumeric() || self.bytes[j] == b'_') {
            j += 1;
        }
        while self.bytes.get(j) == Some(&b'.') && self.bytes.get(j + 1).map_or(false, |c| c.is_ascii_alphanumeric()) {
            j += 1;
            while j < self.bytes.len() && (self.bytes[j].is_ascii_alphanumeric() || self.bytes[j] == b'_') {
                j += 1;
            }
        }
        &self.src[self.i..j]
    }
}

fn is_decl_boundary(c: &Cursor) -> bool {
    // `F name(` / `F  name(` / `F\tname(` — whitespace, then a lowercase
    // identifier. Requiring exactly one space silently swallowed whole
    // declarations; that is a dropped function, not a diagnostic.
    let mut off = 1;
    while matches!(c.peek_at(off), Some(b' ') | Some(b'\t')) {
        off += 1;
    }
    off > 1 && c.peek_at(off).map_or(false, |b| b.is_ascii_lowercase())
}

/// Lex a source string into a flat token stream. Collects all errors rather
/// than stopping at the first one, so the agent sees every problem in one pass.
pub fn lex(source: &str) -> (Vec<Spanned<Token>>, Vec<Diagnostic>) {
    let mut c = Cursor::new(source);
    let mut tokens: Vec<Spanned<Token>> = Vec::new();
    let mut errors: Vec<Diagnostic> = Vec::new();

    // Map a directive text to its token variant. Order matters: longer
    // prefixes first so `#invariant` wins over `#in`.
    const DIRECTIVES: &[(&str, Token)] = &[
        ("#expect_fail", Token::ExpectFail),
        ("#no_mutate", Token::NoMutate),
        ("#invariant", Token::Invariant),
        ("#authority", Token::Authority),
        ("#secret", Token::Secret),
        ("#schema", Token::Schema),
        ("#mock", Token::Mock),
        ("#desc", Token::Desc),
        ("#why", Token::Why),
        ("#cap", Token::Cap),
        ("#ext", Token::Ext),
        ("#sec", Token::Sec),
        ("#out", Token::Out),
        ("#err", Token::ErrRow),
        ("#in", Token::In),
    ];

    while let Some(b) = c.peek() {
        let (line, col) = c.span_here();

        match b {
            b'\n' => {
                tokens.push(Spanned { token: Token::Newline, span: Span::new(c.i as u32, c.i as u32 + 1, line, col) });
                c.bump();
            }
            b' ' | b'\t' | b'\r' => { c.bump(); }

            b'#' => {
                let matched = DIRECTIVES.iter().find(|(s, _)| {
                    c.starts_with(s)
                        && !c.peek_at(s.len()).map_or(false, |b| {
                            b.is_ascii_alphanumeric() || b == b'_'
                        })
                });
                match matched {
                    Some((s, tok)) => {
                        tokens.push(Spanned { token: tok.clone(), span: Span::new(c.i as u32, (c.i + s.len()) as u32, line, col) });
                        c.advance(s.len());
                    }
                    None => {
                        errors.push(Diagnostic::error(line, col, code::PARSE_ERROR, vec![]).with("what", "unknown_directive"));
                        c.bump();
                    }
                }
            }

            b'@' => {
                if c.starts_with("@persist") {
                    tokens.push(Spanned { token: Token::Persist, span: Span::new(c.i as u32, (c.i + 8) as u32, line, col) });
                    c.advance(8);
                } else {
                    let start = c.i;
                    c.bump();
                    let word = c.word();
                    if word.is_empty() {
                        errors.push(Diagnostic::error(line, col, code::PARSE_ERROR, vec![]).with("what", "empty_label"));
                    } else {
                        tokens.push(Spanned { token: Token::Label(word.to_string()), span: Span::new(start as u32, c.i as u32 + word.len() as u32, line, col) });
                        c.advance(word.len());
                    }
                }
            }

            b'F' | b'T' | b'M' | b'O' if is_decl_boundary(&c) => {
                let tok = match b { b'F' => Token::Func, b'T' => Token::Test, b'M' => Token::Migration, _ => Token::Oracle };
                tokens.push(Spanned { token: tok, span: Span::new(c.i as u32, c.i as u32 + 1, line, col) });
                c.bump();
            }

            b'r' if c.peek_at(1).map_or(false, |d| d.is_ascii_digit()) => {
                let start = c.i;
                c.bump();
                let digits = c.word();
                let n: u32 = digits.parse().unwrap_or(u32::MAX);
                tokens.push(Spanned { token: Token::Reg(n), span: Span::new(start as u32, c.i as u32 + digits.len() as u32, line, col) });
                c.advance(digits.len());
            }

            b if b.is_ascii_digit() || (b == b'-' && c.peek_at(1) != Some(b'>')) => {
                let start = c.i;
                if b == b'-' { c.bump(); }
                while c.peek().map_or(false, |d| d.is_ascii_digit()) { c.bump(); }
                let is_float = c.peek() == Some(b'.') && c.peek_at(1).map_or(false, |d| d.is_ascii_digit());
                if is_float {
                    c.bump();
                    while c.peek().map_or(false, |d| d.is_ascii_digit()) { c.bump(); }
                }
                let text = &source[start..c.i];
                let span = Span::new(start as u32, c.i as u32, line, col);
                if is_float {
                    tokens.push(Spanned { token: Token::Float(text.parse().unwrap_or(0.0)), span });
                } else {
                    tokens.push(Spanned { token: Token::Int(text.parse().unwrap_or(0)), span });
                }
            }

            b'"' => {
                let start = c.i;
                c.bump();
                let mut value = String::new();
                let mut closed = false;
                while let Some(ch) = c.peek() {
                    if ch == b'"' { c.bump(); closed = true; break; }
                    if ch == b'\\' {
                        c.bump();
                        // Read one full char, not one byte: a backslash before a
                        // multibyte character used to split the UTF-8 sequence and
                        // panic on the next slice.
                        let next = source[c.i..].chars().next();
                        match next {
                            Some(e) => {
                                value.push(match e {
                                    'n' => '\n',
                                    't' => '\t',
                                    'r' => '\r',
                                    '"' => '"',
                                    '\\' => '\\',
                                    other => other,
                                });
                                c.advance(e.len_utf8());
                            }
                            None => break,
                        }
                        continue;
                    }
                    let ch = source[c.i..].chars().next().unwrap();
                    value.push(ch);
                    c.advance(ch.len_utf8());
                }
                if !closed {
                    errors.push(Diagnostic::error(line, col, code::PARSE_ERROR, vec![]).with("what", "unterminated_string"));
                }
                tokens.push(Spanned { token: Token::Str(value), span: Span::new(start as u32, c.i as u32, line, col) });
            }

            b if b.is_ascii_lowercase() => {
                let word = c.word_with_dots();
                let tok = match word {
                    "ext.call" => Token::ExtCall,
                    "call" => Token::Call, "try" => Token::Try, "need" => Token::Need,
                    "spawn" => Token::Spawn, "join" => Token::Join, "ask" => Token::Ask,
                    "gate" => Token::Gate, "emit" => Token::Emit, "ret" => Token::Ret,
                    "jmp" => Token::Jmp, "br" => Token::Br, "trap" => Token::Trap,
                    "true" => Token::True, "false" => Token::False, "unit" => Token::Unit,
                    "mints" => Token::Mints, "from" => Token::From, "to" => Token::To,
                    "up" => Token::Up, "down" => Token::Down,
                    _ => Token::Ident(word.to_string()),
                };
                tokens.push(Spanned { token: tok, span: Span::new(c.i as u32, (c.i + word.len()) as u32, line, col) });
                c.advance(word.len());
            }

            b if b.is_ascii_uppercase() => {
                let word = c.word();
                tokens.push(Spanned { token: Token::Upper(word.to_string()), span: Span::new(c.i as u32, (c.i + word.len()) as u32, line, col) });
                c.advance(word.len());
            }

            b'_' => {
                tokens.push(Spanned { token: Token::Underscore, span: Span::new(c.i as u32, c.i as u32 + 1, line, col) });
                c.bump();
            }

            _ => {
                let start = c.i;
                let tok = match b {
                    b'-' if c.peek_at(1) == Some(b'>') => { c.bump(); Token::Arrow }
                    b':' => Token::Colon, b',' => Token::Comma,
                    b'(' => Token::LParen, b')' => Token::RParen,
                    b'[' => Token::LBracket, b']' => Token::RBracket,
                    b'{' => Token::LBrace, b'}' => Token::RBrace,
                    b'<' => Token::Lt, b'>' => Token::Gt, b'=' => Token::Eq,
                    b'!' => Token::Bang, b'.' => Token::Dot, b'/' => Token::Slash,
                    _ => {
                        errors.push(Diagnostic::error(line, col, code::PARSE_ERROR, vec![]).with("what", format!("unexpected_char_{}", b as char)));
                        c.bump();
                        continue;
                    }
                };
                c.bump();
                tokens.push(Spanned { token: tok, span: Span::new(start as u32, c.i as u32, line, col) });
            }
        }
    }

    tokens.push(Spanned { token: Token::Eof, span: Span::new(c.i as u32, c.i as u32, c.line, c.col) });
    (tokens, errors)
}
