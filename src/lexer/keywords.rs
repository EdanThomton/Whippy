use std::fmt;

#[derive(Copy, Clone)]
pub enum Keyword {
    ASYNC,
    CONST,
    EXTERNAL,
    INFIX,
    INLINE,
    INTERNAL,
    INTRINSIC,
    LAZY,
    OPERATOR,
    PUBLIC,
    STATIC,

    CONCEPT,
    ENUM,
    FUN,
    LIFETIME,
    STRUCT,
    TRAIT,
    TYPE,
    VAL,
    VAR,

    HAS,
    IS,
    GENERIC,
    USING,
    WHERE,

    AWAIT,
    BREAK,
    CONTINUE,
    DELETE,
    ELSE,
    FOR,
    IF,
    LOOP,
    MATCH,
    RETURN,
    WHILE,
    YIELD,

    FALSE,
    GLOBAL,
    THIS,
    TRUE,

    SYMBOL,

    NOTAKEYWORD
}

impl Keyword {
    pub fn from_string(s: String) -> Keyword {

        match s.as_str() {
            "async" => Keyword::ASYNC,
            "const" => Keyword::CONST,
            "external" => Keyword::EXTERNAL,
            "infix" => Keyword::INFIX,
            "inline" => Keyword::INLINE,
            "internal" => Keyword::INTERNAL,
            "intrinsic" => Keyword::INTRINSIC,
            "lazy" => Keyword::LAZY,
            "operator" => Keyword::OPERATOR,
            "public" => Keyword::PUBLIC,
            "static" => Keyword::STATIC,

            "concept" => Keyword::CONCEPT,
            "enum" => Keyword::ENUM,
            "fun" => Keyword::FUN,
            "lifetime" => Keyword::LIFETIME,
            "struct" => Keyword::STRUCT,
            "trait" => Keyword::TRAIT,
            "type" => Keyword::TYPE,
            "val" => Keyword::VAL,
            "var" => Keyword::VAR,

            "has" => Keyword::HAS,
            "is" => Keyword::IS,
            "generic" => Keyword::GENERIC,
            "using" => Keyword::USING,
            "where" => Keyword::WHERE,

            "await" => Keyword::AWAIT,
            "break" => Keyword::BREAK,
            "continue" => Keyword::CONTINUE,
            "delete" => Keyword::DELETE,
            "else" => Keyword::ELSE,
            "for" => Keyword::FOR,
            "if" => Keyword::IF,
            "loop" => Keyword::LOOP,
            "match" => Keyword::MATCH,
            "return" => Keyword::RETURN,
            "while" => Keyword::WHILE,
            "yield" => Keyword::YIELD,

            "false" => Keyword::FALSE,
            "global" => Keyword::GLOBAL,
            "this" => Keyword::THIS,
            "true" => Keyword::TRUE,

            "symbol" => Keyword::SYMBOL,

            _ => Keyword::NOTAKEYWORD
        }
    }
}

impl fmt::Display for Keyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Keyword::ASYNC => "async",
            Keyword::CONST => "const",
            Keyword::EXTERNAL => "external",
            Keyword::INFIX => "infix",
            Keyword::INLINE => "inline",
            Keyword::INTERNAL => "internal",
            Keyword::INTRINSIC => "intrinsic",
            Keyword::LAZY => "lazy",
            Keyword::OPERATOR => "operator",
            Keyword::PUBLIC => "public",
            Keyword::STATIC => "static",

            Keyword::CONCEPT => "concept",
            Keyword::ENUM => "enum",
            Keyword::FUN => "fun",
            Keyword::LIFETIME => "lifetime",
            Keyword::STRUCT => "struct",
            Keyword::TRAIT => "trait",
            Keyword::TYPE => "type",
            Keyword::VAL => "val",
            Keyword::VAR => "var",

            Keyword::HAS => "has",
            Keyword::IS => "is",
            Keyword::GENERIC => "generic",
            Keyword::USING => "using",
            Keyword::WHERE => "where",

            Keyword::AWAIT => "await",
            Keyword::BREAK => "break",
            Keyword::CONTINUE => "continue",
            Keyword::DELETE => "delete",
            Keyword::ELSE => "else",
            Keyword::FOR => "for",
            Keyword::IF => "if",
            Keyword::LOOP => "loop",
            Keyword::MATCH => "match",
            Keyword::RETURN => "return",
            Keyword::WHILE => "while",
            Keyword::YIELD => "yield",

            Keyword::FALSE => "false",
            Keyword::GLOBAL => "global",
            Keyword::THIS => "this",
            Keyword::TRUE => "true",

            Keyword::SYMBOL => "symbol",
            
            Keyword::NOTAKEYWORD => "NOTAKEYWORD",
        })
    }
}