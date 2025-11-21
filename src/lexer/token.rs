use std::fmt;

use crate::lexer::{keywords::Keyword, symbols::Symbol};

#[derive(Clone)]
pub struct InitialToken {
    pub kind: InitialTokenKind,
    pub len: usize
}

#[derive(Clone)]
pub enum InitialTokenKind {
    Unknown,
    EOF,
    Whitespace,

    // comments
    LineComment,
    BlockComment(bool),

    SingleToken(char),

    // identifiers
    Identifier(String),

    // literals
    Numerical(String),

    Char(String),

    Str(String),

    Unfinished,
}

#[derive(Clone)]
pub enum Token {
    Identifier(String),
    Keyword(Keyword),
    Symbol(Symbol),
    NumericLiteral(String),
    CharLiteral(String),
    StrLiteral(String)
}

impl fmt::Display for InitialToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match &self.kind {
            InitialTokenKind::Unknown => format!("Unknown "),
            InitialTokenKind::EOF => format!(""),
            InitialTokenKind::Whitespace => format!(""),
            InitialTokenKind::LineComment => format!("// ... // "),
            InitialTokenKind::BlockComment(c) => format!("/* ... {}", if *c {"*/ "} else {""}),
            InitialTokenKind::SingleToken(t) => format!("{} ", t),
            InitialTokenKind::Identifier(s) => format!("{} ", s),
            InitialTokenKind::Unfinished => format!("UNF "),
            InitialTokenKind::Numerical(v) => format!("{} ", v),
            InitialTokenKind::Char(v) => format!("\'{}\' ", v),
            InitialTokenKind::Str(v) => format!("\"{}\" ", v),
        })
    }
}

impl fmt::Debug for InitialToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Token({}, {})", match &self.kind {
            InitialTokenKind::Unknown => format!("Unknown"),
            InitialTokenKind::EOF => format!("EndOfFile"),
            InitialTokenKind::Whitespace => format!("Whitespace"),
            InitialTokenKind::LineComment => format!("LineComment"),
            InitialTokenKind::BlockComment(c) => format!("BlockComment(closed={})", c),
            InitialTokenKind::SingleToken(t) => format!("SingleToken({})", t),
            InitialTokenKind::Identifier(s) => format!("Identifier({})", s),
            InitialTokenKind::Numerical(v) => format!("Numerical({})", v),
            InitialTokenKind::Char(v) => format!("Character(\'{}\') ", v),
            InitialTokenKind::Str(v) => format!("String(\"{}\") ", v),
            InitialTokenKind::Unfinished => format!("Unfinished"),
        }, self.len)
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Token::Identifier(i) => format!("{}", i),
            Token::Keyword(kw) => format!("{}", kw),
            Token::Symbol(s) => format!("{}", s),
            Token::NumericLiteral(l) => format!("{}", l),
            Token::CharLiteral(l) => format!("'{}'", l),
            Token::StrLiteral(l) => format!("\"{}\"", l),
        })
    }
}
impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Token::Identifier(i) => format!("{}", i),
            Token::Keyword(kw) => format!("\x1b[35m[{}]\x1b[0m", kw),
            Token::Symbol(s) => format!("\x1b[36m{}\x1b[0m", s),
            Token::NumericLiteral(l) => format!("\x1b[93m{}\x1b[0m", l),
            Token::CharLiteral(l) => format!("\x1b[92m'{}'\x1b[0m", l),
            Token::StrLiteral(l) => format!("\x1b[32m\"{}\"\x1b[0m", l),
        })
    }
}