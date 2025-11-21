pub mod token;
pub mod cursor;
pub mod keywords;
pub mod symbols;

use cursor::Cursor;
use cursor::EOF_CHAR;
use token::InitialToken;
use token::InitialTokenKind;
use token::Token;
use symbols::Symbol;

use unicode_xid::UnicodeXID;

use crate::lexer::keywords::Keyword;

pub fn is_whitespace(c: char) -> bool {
    match c {
        '\u{000A}' => true,
        '\u{000B}' => true,
        '\u{000C}' => true,
        '\u{000D}' => true,
        '\u{0085}' => true,
        '\u{2028}' => true,
        '\u{2029}' => true,
        '\u{200E}' => true,
        '\u{200F}' => true,
        '\u{0009}' => true,
        '\u{0020}' => true,
        _ => false
    }
}

pub fn is_vertical_whitespace(c: char) -> bool {
    match c {
        '\u{000A}' => true,
        '\u{000B}' => true,
        '\u{000C}' => true,
        '\u{000D}' => true,
        '\u{0085}' => true,
        '\u{2028}' => true,
        '\u{2029}' => true,
        _ => false
    }
}

pub struct Lexer<'a> {
    cursor: Cursor<'a>,
    pub finished: bool,
    pub tokens: Vec<InitialToken>
}

impl<'a> Lexer<'a> {

    pub fn new(input: &'a str) -> Lexer<'a> {
        Lexer {
            cursor: Cursor::new(input),
            finished: false,
            tokens: Vec::new()
        }
    }

    pub fn lex(&mut self) -> Vec<Token> {
        while !self.finished {
            self.advance_token_initial();
        }

        self.group_tokens_and_keywords()
    }

    pub fn advance_token_initial(&mut self) -> InitialToken {
        let c = self.cursor.next();
        if c == EOF_CHAR {
            self.finished = true;
            return InitialToken{kind: InitialTokenKind::EOF, len: 0};
        }
        let token = match c {
            // whitespace
            c if is_whitespace(c) => {
                let l = self.cursor.eat_while(|n| is_whitespace(n)).unwrap_or("".to_string()).len();
                InitialToken{kind: InitialTokenKind::Whitespace, len: l}
            }
            // identifiers
            c if c.is_xid_start() => {
                let s = self.cursor.eat_while(|n| n.is_xid_continue());
                match s {
                    Ok(i) => {
                        let mut r = i.clone();
                        r.insert(0, c);
                        InitialToken{kind: InitialTokenKind::Identifier( r ), len: i.len()}
                    }
                    Err(i) => {
                        self.finished = true;
                        let mut r = i.clone();
                        r.insert(0, c);
                        InitialToken{kind: InitialTokenKind::Unfinished, len: i.len()}
                    },
                }
            }

            c @ '0'..='9' => {
                let mut result = String::new();
                match self.cursor.peak_next() {
                    non_d @ ('x' | 'o' | 'b') if c == '0' => {
                        result.push('0');
                        result.push(non_d);
                    }
                    _ => {
                        result.push(c);
                    }
                }
                let mut pc = 0;
                let num = self.cursor.eat_while(
                    |n| {
                        let p = n=='.' && pc == 0;
                        if p { pc += 1; }
                        ('0'..='9').contains(&n) || p
                    }
                );
                let suffix = self.cursor.eat_while(|n| n.is_xid_continue());

                if num.is_err() || suffix.is_err() {
                    return InitialToken{kind: InitialTokenKind::Unfinished, len: 1};
                }
                result += &num.unwrap();
                result += &suffix.unwrap();

                InitialToken{kind: InitialTokenKind::Numerical(result.clone()), len: result.len()}
            }

            '"' => {
                let mut pc = '"';
                let s = self.cursor.eat_until(
                    |n| {
                        let p = n == '"' && pc != '\\';
                        pc = n;
                        p
                    }
                );
                match s {
                    Ok(value) => InitialToken{kind: InitialTokenKind::Str(value.clone()), len: value.len()},
                    Err(value) => InitialToken{kind: InitialTokenKind::Unfinished, len: value.len()},
                }
            }
            '\'' => {
                let mut pc = '\'';
                let s = self.cursor.eat_until(
                    |n| {
                        let p = n == '\'' && pc != '\\';
                        pc = n;
                        p
                    }
                );
                match s {
                    Ok(value) => InitialToken{kind: InitialTokenKind::Char(value.clone()), len: value.len()},
                    Err(value) => InitialToken{kind: InitialTokenKind::Unfinished, len: value.len()},
                }
            }

            '/' => match self.cursor.peak_next() {
                '/' => {
                    let r = self.cursor.eat_until(|n| is_vertical_whitespace(n));
                    match r {
                        Ok(s) => InitialToken{kind: InitialTokenKind::LineComment, len: s.len()},
                        Err(s) => {
                            self.finished = true;
                            InitialToken{kind: InitialTokenKind::LineComment, len: s.len()}
                        },
                    }
                }
                '*' => {
                    let mut p = '/';
                    let r = self.cursor.eat_until(
                        |n| {
                            let is_end = p == '*' && n == '/';
                            p = n;
                            is_end
                        }
                    );
                    match r {
                        Ok(s) => InitialToken{kind: InitialTokenKind::BlockComment(true), len: s.len()},
                        Err(s) => {
                            self.finished = true;
                            InitialToken{kind: InitialTokenKind::BlockComment(false), len: s.len()}
                        }
                    }
                }
                _ => InitialToken{kind: InitialTokenKind::SingleToken('/'), len: 1}
            }

            // grouping
            '{' => InitialToken{kind: InitialTokenKind::SingleToken('{'), len: 1},
            '}' => InitialToken{kind: InitialTokenKind::SingleToken('}'), len: 1},
            '[' => InitialToken{kind: InitialTokenKind::SingleToken('['), len: 1},
            ']' => InitialToken{kind: InitialTokenKind::SingleToken(']'), len: 1},
            '(' => InitialToken{kind: InitialTokenKind::SingleToken('('), len: 1},
            ')' => InitialToken{kind: InitialTokenKind::SingleToken(')'), len: 1},
            '<' => InitialToken{kind: InitialTokenKind::SingleToken('<'), len: 1},
            '>' => InitialToken{kind: InitialTokenKind::SingleToken('>'), len: 1},

            // punctuation/operators
            ':' => InitialToken{kind: InitialTokenKind::SingleToken(':'), len: 1},
            ';' => InitialToken{kind: InitialTokenKind::SingleToken(';'), len: 1},
            ',' => InitialToken{kind: InitialTokenKind::SingleToken(','), len: 1},
            '.' => InitialToken{kind: InitialTokenKind::SingleToken('.'), len: 1},
            '+' => InitialToken{kind: InitialTokenKind::SingleToken('+'), len: 1},
            '-' => InitialToken{kind: InitialTokenKind::SingleToken('-'), len: 1},
            '*' => InitialToken{kind: InitialTokenKind::SingleToken('*'), len: 1},
            '%' => InitialToken{kind: InitialTokenKind::SingleToken('%'), len: 1},
            '^' => InitialToken{kind: InitialTokenKind::SingleToken('^'), len: 1},
            '&' => InitialToken{kind: InitialTokenKind::SingleToken('&'), len: 1},
            '|' => InitialToken{kind: InitialTokenKind::SingleToken('|'), len: 1},
            '!' => InitialToken{kind: InitialTokenKind::SingleToken('!'), len: 1},
            '?' => InitialToken{kind: InitialTokenKind::SingleToken('?'), len: 1},
            '~' => InitialToken{kind: InitialTokenKind::SingleToken('~'), len: 1},
            '=' => InitialToken{kind: InitialTokenKind::SingleToken('='), len: 1},
            
            _ => InitialToken{kind: InitialTokenKind::Unknown, len: 1}
        };
        self.tokens.push(token.clone());
        token
    }

    pub fn group_tokens_and_keywords(&self) -> Vec<Token> {

        let mut output = Vec::<Token>::new();

        let cloned = self.tokens.clone();
        let mut itr = cloned.iter();
        let mut skip = 0;
        for tok in self.tokens.clone() {
            itr.next();
            if skip > 0 {
                skip -=  1;
                continue;
            }

            match tok.clone().kind {
                InitialTokenKind::Unknown => {/* error */},
                InitialTokenKind::EOF => {},
                InitialTokenKind::Whitespace => {},
                InitialTokenKind::LineComment => {},
                InitialTokenKind::BlockComment(_) => {},
                InitialTokenKind::SingleToken(t) => {
                    let mut itr_2 = itr.clone();
                    let n0 = &itr_2.next().unwrap_or(&InitialToken{kind: InitialTokenKind::Unknown, len: 0}).kind;
                    let n1 = &itr_2.next().unwrap_or(&InitialToken{kind: InitialTokenKind::Unknown, len: 0}).kind;
                    let sym = match t {
                        '{' => Symbol::OpenBrace,
                        '}' => Symbol::CloseBrace,
                        '[' => Symbol::OpenBracket,
                        ']' => Symbol::CloseBracket,
                        '(' => Symbol::OpenParen,
                        ')' => Symbol::CloseParen,
                        '<' => match (n0, n1) {
                            (InitialTokenKind::SingleToken('='), _) => {skip = 1; Symbol::Lte}
                            (InitialTokenKind::SingleToken('<'), InitialTokenKind::SingleToken('=')) => {skip = 2; Symbol::LeftShiftAssign}
                            (InitialTokenKind::SingleToken('<'), _) => {skip = 1; Symbol::LeftShift}
                            (_, _) => Symbol::Lt
                        }
                        '>' => match (n0, n1) {
                            (InitialTokenKind::SingleToken('='), _) => {skip = 1; Symbol::Gte}
                            (InitialTokenKind::SingleToken('>'), InitialTokenKind::SingleToken('=')) => {skip = 2; Symbol::RightShiftAssign}
                            (InitialTokenKind::SingleToken('>'), _) => {skip = 1; Symbol::RightShift}
                            (_, _) => Symbol::Gt
                        }
                        ':' => match n0 {
                            InitialTokenKind::SingleToken(':') => {skip = 1; Symbol::ScopeRes}
                            _ => Symbol::Colon
                        },
                        ';' => Symbol::Semicolon,
                        ',' => Symbol::Colon,
                        '.' => match (n0, n1) {
                            (InitialTokenKind::SingleToken('.'), InitialTokenKind::SingleToken('<')) => {skip = 2; Symbol::RangeExclusive}
                            (InitialTokenKind::SingleToken('.'), _) => {skip = 1; Symbol::RangeInclusive}
                            (_, _) => Symbol::Dot
                        },
                        '=' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::Equals}
                            _ => Symbol::Assign
                        },
                        '+' => match n0 {
                            InitialTokenKind::SingleToken('+') => {skip = 1; Symbol::Increment}
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::PlusAssign}
                            _ => Symbol::Plus
                        },
                        '-' => match n0 {
                            InitialTokenKind::SingleToken('-') => {skip = 1; Symbol::Decrement}
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::MinusAssign}
                            InitialTokenKind::SingleToken('>') => {skip = 1; Symbol::Then}
                            _ => Symbol::Minus
                        },
                        '*' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::TimesAssign}
                            _ => Symbol::Times
                        },
                        '/' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::DivAssign}
                            _ => Symbol::Div
                        },
                        '%' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::RemAssign}
                            _ => Symbol::Rem
                        },
                        '^' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::CaretAssign}
                            _ => Symbol::Caret
                        },
                        '&' => match (n0, n1) {
                            (InitialTokenKind::SingleToken('='), _) => {skip = 1; Symbol::AndAssign}
                            (InitialTokenKind::SingleToken('&'), InitialTokenKind::SingleToken('=')) => {skip = 2; Symbol::BooleanAndAssign}
                            (InitialTokenKind::SingleToken('&'), _) => {skip = 1; Symbol::BooleanAnd}
                            (_, _) => Symbol::And
                        },
                        '|' => match (n0, n1) {
                            (InitialTokenKind::SingleToken('='), _) => {skip = 1; Symbol::OrAssign}
                            (InitialTokenKind::SingleToken('|'), InitialTokenKind::SingleToken('=')) => {skip = 2; Symbol::BooleanOrAssign}
                            (InitialTokenKind::SingleToken('|'), _) => {skip = 1; Symbol::BooleanOr}
                            (_, _) => Symbol::Or
                        },
                        '!' => match n0 {
                            InitialTokenKind::SingleToken('=') => {skip = 1; Symbol::NotEquals}
                            _ => Symbol::Exclamation
                        },
                        '?' => Symbol::Question,
                        '~' => Symbol::Tilda,
                        _ => Symbol::NOTASYMBOL
                    };
                    output.push(Token::Symbol(sym));
                },
                InitialTokenKind::Identifier(i) => {
                    let as_kw = Keyword::from_string(i.clone());
                    match as_kw {
                        Keyword::NOTAKEYWORD => output.push(Token::Identifier(i)),
                        _ => output.push(Token::Keyword(as_kw))
                    }
                },
                InitialTokenKind::Numerical(l) => {
                    output.push(Token::NumericLiteral(l));
                },
                InitialTokenKind::Char(l) => {
                    output.push(Token::CharLiteral(l));
                },
                InitialTokenKind::Str(l) => {
                    output.push(Token::StrLiteral(l))
                },
                InitialTokenKind::Unfinished => {/* error */},
            }
        }

        return output;

    }

}