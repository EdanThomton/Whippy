use std::fmt;

#[derive(Copy, Clone)]
pub enum Symbol {
    // grouping
    OpenBrace,          // {
    CloseBrace,         // }
    OpenBracket,        // [
    CloseBracket,       // ]
    OpenParen,          // (
    CloseParen,         // )
    Lt,                 // <
    Gt,                 // >

    // nongrouping
    Colon,              // :
    Semicolon,          // ;
    Comma,              // ,
    Dot,                // .
    Assign,             // =

    Plus,               // +
    Minus,              // -
    Times,              // *
    Div,                // /
    Rem,                // %
    Caret,              // ^
    And,                // &
    Or,                 // |

    Exclamation,        // !
    Question,           // ?
    Tilda,              // ~

    // multiple-character
    Lte,                // <=
    Gte,                // >=
    Equals,             // ==
    NotEquals,          // !=
    BooleanAnd,         // &&
    BooleanOr,          // ||

    LeftShift,          // <<
    RightShift,         // >>
    Increment,          // ++
    Decrement,          // --
    PlusAssign,         // +=
    MinusAssign,        // -=
    TimesAssign,        // *=
    DivAssign,          // /=
    RemAssign,          // %=
    CaretAssign,        // ^=
    AndAssign,          // &=
    OrAssign,           // |=
    LeftShiftAssign,    // <<=
    RightShiftAssign,   // >>=
    BooleanAndAssign,   // &&=
    BooleanOrAssign,    // ||=

    RangeInclusive,     // ..
    RangeExclusive,     // ..<

    Then,               // ->
    ScopeRes,           // ::

    NOTASYMBOL
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Symbol::OpenBrace => "{",
            Symbol::CloseBrace => "}",
            Symbol::OpenBracket => "[",
            Symbol::CloseBracket => "]",
            Symbol::OpenParen => "(",
            Symbol::CloseParen => ")",
            Symbol::Lt => "<",
            Symbol::Gt => ">",
            Symbol::Colon => ":",
            Symbol::Semicolon => ";",
            Symbol::Comma => ",",
            Symbol::Dot => ".",
            Symbol::Assign => "=",
            Symbol::Plus => "+",
            Symbol::Minus => "-",
            Symbol::Times => "*",
            Symbol::Div => "/",
            Symbol::Rem => "%",
            Symbol::Caret => "^",
            Symbol::And => "&",
            Symbol::Or => "|",
            Symbol::Exclamation => "!",
            Symbol::Question => "?",
            Symbol::Tilda => "~",
            Symbol::Lte => "<=",
            Symbol::Gte => ">=",
            Symbol::Equals => "==",
            Symbol::NotEquals => "!=",
            Symbol::BooleanAnd => "&&",
            Symbol::BooleanOr => "||",
            Symbol::LeftShift => "<<",
            Symbol::RightShift => ">>",
            Symbol::Increment => "++",
            Symbol::Decrement => "--",
            Symbol::PlusAssign => "+=",
            Symbol::MinusAssign => "-=",
            Symbol::TimesAssign => "*=",
            Symbol::DivAssign => "/=",
            Symbol::RemAssign => "%=",
            Symbol::CaretAssign => "^=",
            Symbol::AndAssign => "&=",
            Symbol::OrAssign => "|=",
            Symbol::LeftShiftAssign => "<<=",
            Symbol::RightShiftAssign => ">>=",
            Symbol::BooleanAndAssign => "&&=",
            Symbol::BooleanOrAssign => "||=",
            Symbol::RangeInclusive => "..",
            Symbol::RangeExclusive => "..<",
            Symbol::Then => "->",
            Symbol::ScopeRes => "::",
            Symbol::NOTASYMBOL => "NOTASYMBOL",
        })
    }
}