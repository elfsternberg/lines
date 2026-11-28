use std::fmt::Display;
use std::iter::Peekable;
use std::range::Range;

/*
 * number = INTEGER;
 * separator = `,`;
 * sequencer = ':';
 * ranger = `+`;
 */

#[derive(Debug, PartialEq, Clone, Copy)]
enum Token {
    Number(usize),
    Separator,
    Sequencer,
    Ranger,
    Eof,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ParseError(String);

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ParseError {}

fn lex_number<T: Iterator<Item = char>>(c: char, iter: &mut Peekable<T>) -> usize {
    // This will be developer error if it fails, so it's correct to panic.
    let mut number = c
        .to_string()
        .parse::<usize>()
        .expect("Expected a numeral here");
    while let Some(Ok(digit)) = iter.peek().map(|c| c.to_string().parse::<usize>()) {
        number = number * 10 + digit;
        iter.next();
    }
    number
}

fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut result = Vec::new();
    let mut it = input.chars().peekable();
    while let Some(&c) = it.peek() {
        match c {
            '0'..='9' => {
                it.next();
                let n = lex_number(c, &mut it);
                result.push(Token::Number(n));
            }
            ',' => {
                it.next();
                result.push(Token::Separator);
            }
            ':' => {
                it.next();
                result.push(Token::Sequencer);
            }
            '+' => {
                it.next();
                result.push(Token::Ranger);
            }
            _ => {
                return Err(format!("unexpected character {}", c));
            }
        }
    }
    Ok(result)
}

struct Parser {
    pos: usize,
    tokens: Vec<Token>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> &Token {
        if self.is_eof() {
            &Token::Eof
        } else {
            &self.tokens[self.pos]
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn parse_range(&mut self) -> Result<Range<usize>, ParseError> {
        let Token::Number(start) = *self.peek() else {
            return Err(ParseError(format!(
                "expected a number at start {}",
                self.pos
            )));
        };
        self.advance();

        let op = *self.peek();
        match op {
            Token::Separator | Token::Eof => Ok(Range {
                start,
                end: start + 1,
            }),
            Token::Sequencer | Token::Ranger => {
                self.advance();
                let Token::Number(end) = *self.peek() else {
                    return Err(ParseError(format!("expected a number at end {}", self.pos)));
                };
                self.advance();
                let [start, end] = if op == Token::Sequencer && end < start {
                    [end, start]
                } else {
                    [start, end]
                };
                let end = if op == Token::Sequencer {
                    end + 1
                } else {
                    end + start + 1
                };
                Ok(Range { start, end })
            }
            Token::Number(_) => Err(ParseError(format!(
                "multiple numeric tokens should not be possible at {}",
                self.pos
            ))),
        }
    }

    fn parse_ranges(&mut self) -> Result<Vec<Range<usize>>, ParseError> {
        let mut ranges = Vec::<Range<usize>>::new();
        while !self.is_eof() {
            let result = self.parse_range()?;
            ranges.push(result);
            if !self.is_eof() && self.peek() != &Token::Separator {
                return Err(ParseError(format!("unexpected character at {}", self.pos)));
            }
            self.advance();
        }
        Ok(ranges)
    }
}

pub fn parse_line_ranges(input: &str) -> Result<Vec<Range<usize>>, ParseError> {
    let start = if input.chars().nth(0) == Some('-') {
        1
    } else {
        0
    };
    let tokens = match lex(&input[start..]) {
        Ok(tokens) => tokens,
        Err(s) => {
            return Err(ParseError(s));
        }
    };

    Parser::new(tokens).parse_ranges()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_empty() {
        let tokens = lex("").unwrap();
        assert_eq!(tokens.len(), 0);
    }

    #[test]
    fn lex_number() {
        let tokens = lex("40").unwrap();
        assert_eq!(tokens, [Token::Number(40)]);
    }

    #[test]
    fn lex_sequence() {
        let tokens = lex("40:50").unwrap();
        assert_eq!(
            tokens,
            [Token::Number(40), Token::Sequencer, Token::Number(50)]
        );
    }

    #[test]
    fn lex_ranger() {
        let tokens = lex("40+10").unwrap();
        assert_eq!(
            tokens,
            [Token::Number(40), Token::Ranger, Token::Number(10)]
        );
    }

    #[test]
    fn lex_bad_char() {
        let tokens = lex("?");
        assert_eq!(tokens, Err("unexpected character ?".to_string()));
    }

    #[test]
    fn parse_empty() {
        let result = parse_line_ranges("").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn parse_one_line() {
        let result = parse_line_ranges("40").unwrap();
        dbg!(&result);
        assert_eq!(result, [Range { start: 40, end: 41 }]);
    }

    #[test]
    fn parse_two_lines() {
        let result = parse_line_ranges("40,50").unwrap();
        dbg!(&result);
        assert_eq!(
            result,
            [Range { start: 40, end: 41 }, Range { start: 50, end: 51 }]
        );
    }

    #[test]
    fn parse_sequence() {
        let result = parse_line_ranges("40:50").unwrap();
        dbg!(&result);
        assert_eq!(result, [Range { start: 40, end: 51 }]);
    }

    #[test]
    fn parse_reversed_sequence() {
        let result = parse_line_ranges("50:40").unwrap();
        dbg!(&result);
        assert_eq!(result, [Range { start: 40, end: 51 }]);
    }

    #[test]
    fn parse_range() {
        let result = parse_line_ranges("50+40").unwrap();
        dbg!(&result);
        assert_eq!(result, [Range { start: 50, end: 91 }]);
    }

    #[test]
    fn parse_complex() {
        let result = parse_line_ranges("50+40,10:20,4").unwrap();
        dbg!(&result);
        assert_eq!(
            result,
            [
                Range { start: 50, end: 91 },
                Range { start: 10, end: 21 },
                Range { start: 4, end: 5 }
            ]
        );
    }
}
