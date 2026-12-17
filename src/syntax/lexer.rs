use crate::syntax::parser::Syntax;

use Syntax::*;

/// A lexed token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Token {
    pub len: usize,
    pub kind: Syntax,
}

/// The facts lexer.
pub struct Lexer<'a> {
    source: &'a str,
    pos: usize,
    escape: bool,
    /// Whether an operand may start here, so that `+` or `-` in front of a
    /// number is its sign rather than an operator.
    operand: bool,
}

impl<'a> Lexer<'a> {
    /// Construct a new lexer.
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            pos: 0,
            escape: false,
            operand: true,
        }
    }

    /// Peek the next character.
    fn peek(&self) -> Option<char> {
        self.source.get(self.pos..)?.chars().next()
    }

    /// Peek the next next character.
    fn peek2(&mut self) -> Option<(char, char)> {
        let mut it = self.source.get(self.pos..)?.chars();
        Some((it.next()?, it.next().unwrap_or_default()))
    }

    /// Step to the next character.
    fn step(&mut self) {
        if let Some(c) = self.source.get(self.pos..).and_then(|s| s.chars().next()) {
            self.pos = self.pos.saturating_add(c.len_utf8());
        }
    }

    /// Consume the rest of a number, returning whether anything was consumed.
    fn consume_number(&mut self, mut dot: bool) -> bool {
        let start = self.pos;

        while let Some((a, b)) = self.peek2() {
            match (a, b) {
                ('0'..='9', _) => {
                    self.step();
                }
                ('.', _) if !dot => {
                    self.step();
                    dot = true;
                }
                ('e' | 'E', '-' | '+' | '0'..='9') => {
                    self.step();

                    if let Some('-' | '+') = self.peek() {
                        self.step();
                    }

                    while let Some('0'..='9') = self.peek() {
                        self.step();
                    }
                }
                _ => {
                    break;
                }
            }
        }

        self.pos > start
    }

    fn consume_word(&mut self) -> bool {
        let start = self.pos;

        // Letters of any script, so that names like `π`, `Ω` and the `μ` in
        // `μm` are words.
        while let Some(c) = self.peek() {
            if !(c.is_alphabetic() || matches!(c, '0'..='9' | '°' | '\'')) {
                break;
            }

            self.step();
        }

        self.pos > start
    }

    fn consume_escaped_word(&mut self) -> bool {
        let start = self.pos;

        while matches!(self.peek(), Some(c) if !c.is_whitespace() && c != '}') {
            self.step();
        }

        self.pos > start
    }

    /// Consume until ws.
    fn consume_whitespace(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.step();
        }
    }

    /// Next escaped sequence.
    fn next_escape(&mut self) -> Option<Token> {
        let start = self.pos;
        let c = self.peek()?;

        let kind = match c {
            c if c.is_whitespace() => {
                self.consume_whitespace();
                WHITESPACE
            }
            '}' => {
                self.step();
                self.escape = false;
                CLOSE_BRACE
            }
            _ => {
                if self.consume_escaped_word() {
                    WORD
                } else {
                    self.step();
                    ERROR
                }
            }
        };

        Some(Token {
            len: self.pos.saturating_sub(start),
            kind,
        })
    }

    /// Next sequence outside of braces.
    fn next_plain(&mut self) -> Option<Token> {
        let start = self.pos;
        let c = self.peek()?;

        let kind = match c {
            c if c.is_whitespace() => {
                self.consume_whitespace();
                WHITESPACE
            }
            '{' => {
                self.step();
                self.escape = true;
                OPEN_BRACE
            }
            '.' => {
                self.step();

                if !self.consume_number(true) {
                    ERROR
                } else {
                    NUMBER
                }
            }
            ',' => {
                self.step();
                COMMA
            }
            '0'..='9' => {
                self.consume_number(false);
                NUMBER
            }
            '*' => {
                self.step();

                if matches!(self.peek(), Some('*')) {
                    self.step();
                    STARSTAR
                } else {
                    STAR
                }
            }
            '/' => {
                self.step();
                SLASH
            }
            '+' => {
                self.step();

                if self.operand && self.consume_number(false) {
                    NUMBER
                } else {
                    PLUS
                }
            }
            '-' => {
                self.step();

                if self.operand && self.consume_number(false) {
                    NUMBER
                } else {
                    DASH
                }
            }
            '^' => {
                self.step();
                CARET
            }
            '%' => {
                self.step();
                PERCENTAGE
            }
            '(' => {
                self.step();
                OPEN_PAREN
            }
            ')' => {
                self.step();
                CLOSE_PAREN
            }
            _ => {
                if self.consume_word() {
                    match self.source.get(start..self.pos) {
                        Some("to") => TO,
                        _ => WORD,
                    }
                } else {
                    self.step();
                    ERROR
                }
            }
        };

        Some(Token {
            len: self.pos.saturating_sub(start),
            kind,
        })
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let token = if self.escape {
            self.next_escape()?
        } else {
            self.next_plain()?
        };

        if token.kind != WHITESPACE {
            self.operand = matches!(
                token.kind,
                STAR | STARSTAR | SLASH | PLUS | DASH | CARET | OPEN_PAREN | COMMA | TO
            );
        }

        Some(token)
    }
}

#[cfg(test)]
mod tests {
    use super::Lexer;
    use crate::syntax::parser::Syntax::{self, *};

    fn lex(source: &str) -> Vec<(Syntax, usize)> {
        Lexer::new(source).map(|t| (t.kind, t.len)).collect()
    }

    #[test]
    fn escaped_words() {
        assert_eq!(
            lex("{population finland} to"),
            [
                (OPEN_BRACE, 1),
                (WORD, 10),
                (WHITESPACE, 1),
                (WORD, 7),
                (CLOSE_BRACE, 1),
                (WHITESPACE, 1),
                (TO, 2),
            ]
        );
    }

    #[test]
    fn unicode_words() {
        assert_eq!(lex("π"), [(WORD, 2)]);
        assert_eq!(lex("3μm"), [(NUMBER, 1), (WORD, 3)]);
        assert_eq!(lex("3Ω"), [(NUMBER, 1), (WORD, 2)]);
    }

    #[test]
    fn signed_numbers() {
        for source in [
            "-1", " +1", "*-1", "**-1", "/-1", "+-1", "--1", "^-1", "(-1", ",-1", "to -1",
        ] {
            assert_eq!(lex(source).last(), Some(&(NUMBER, 2)), "{source}");
        }

        for source in ["1-1", "1 +1", "a-1", "1%-1", "()-1", "{a}-1"] {
            assert_eq!(lex(source).last(), Some(&(NUMBER, 1)), "{source}");
        }
    }
}
