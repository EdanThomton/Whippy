use std::str::Chars;

pub struct Cursor<'a> {

    chars: Chars<'a>,
    pos: usize

}

pub const EOF_CHAR: char = '\0';

impl<'a> Cursor<'a> {

    pub fn new(input: &'a str) -> Cursor<'a> {
        Cursor {
            chars: input.chars(),
            pos: 0
        }
    }

    pub fn next(&mut self) -> char {
        self.pos += 1;
        self.chars.next().unwrap_or(EOF_CHAR)
    }
    pub fn peak_next(&mut self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }

    pub fn eat_while(&mut self, mut func: impl FnMut(char) -> bool) -> Result<String, String> {
        let mut s: String = String::new();
        let mut c: char;
        loop {
            c = self.peak_next();
            if c == EOF_CHAR {
                break Err(s);
            }
            if !func(c) {
                break Ok(s);
            }
            s.push(c);
            self.next();
        }
    }

    pub fn eat_until(&mut self, mut func: impl FnMut(char) -> bool) -> Result<String, String> {
        let mut s: String = String::new();
        let mut c: char;
        loop {
            c = self.next();
            if c == EOF_CHAR {
                break Err(s);
            }
            if func(c) {
                break Ok(s);
            }
            s.push(c);
        }
    }

}