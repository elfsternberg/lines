use crate::span::Span;
use std::fmt::Display;
use std::iter::Peekable;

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

fn lex_number<T: Iterator<Item = char>>(
    c: char,
    it: &mut Peekable<T>,
) -> Result<usize, ParseError> {
    let mut number = String::new();
    number.push(c);

    while let Some(c) = it.peek() {
        match c.to_digit(10) {
            Some(_) => {
                number.push(*c);
            }
            None => break,
        }
        it.next();
    }
    match number.parse::<usize>() {
        Ok(n) => Ok(n),
        Err(_) => Err(ParseError(format!(
            "could not parse {:?} as a number",
            number
        ))),
    }
}

fn lex(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut result = Vec::new();
    let mut it = input.chars().peekable();
    while let Some(&c) = it.peek() {
        match c {
            '0'..='9' => {
                it.next();
                let n = lex_number(c, &mut it)?;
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
                return Err(ParseError(format!("unexpected character {}", c)));
            }
        }
    }
    Ok(result)
}

struct Parser {
    pos: usize,
    tokens: Vec<Token>,
}

pub fn span(start: usize, end: Option<usize>) -> Result<Span, ParseError> {
    Ok(Span { start, end })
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

    fn parse_range(&mut self) -> Result<Span, ParseError> {
        let Token::Number(start) = *self.peek() else {
            return Err(ParseError(format!(
                "expected a number at start {}",
                self.pos
            )));
        };
        self.advance();

        let op = *self.peek();
        match op {
            Token::Separator | Token::Eof => span(start, Some(start)),
            Token::Sequencer => {
                self.advance();
                match *self.peek() {
                    Token::Number(end) => {
                        self.advance();
                        if end < start {
                            span(end, Some(start))
                        } else {
                            span(start, Some(end))
                        }
                    }
                    Token::Eof => span(start, None),
                    _ => Err(ParseError(format!("expected a number at end {}", self.pos))),
                }
            }
            Token::Ranger => {
                self.advance();
                match *self.peek() {
                    Token::Number(end) => {
                        self.advance();
                        span(start, Some(start + end))
                    }
                    _ => Err(ParseError(format!("expected a number at end {}", self.pos))),
                }
            }
            Token::Number(_) => Err(ParseError(format!(
                "multiple numeric tokens should not be possible at {}",
                self.pos
            ))),
        }
    }

    fn parse_ranges(&mut self) -> Result<Vec<Span>, ParseError> {
        let mut ranges = Vec::<Span>::new();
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

pub fn parse_line_ranges(input: &str) -> Result<Vec<Span>, ParseError> {
    let start = if input.starts_with('-') { 1 } else { 0 };
    let tokens = lex(&input[start..])?;
    Parser::new(tokens).parse_ranges()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn samp(start: usize, end: Option<usize>) -> Span {
        Span { start, end }
    }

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
        assert_eq!(
            tokens,
            Err(ParseError("unexpected character ?".to_string()))
        );
    }

    #[test]
    fn parse_empty() {
        let result = parse_line_ranges("").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn parse_one_line() {
        let result = parse_line_ranges("40").unwrap();
        assert_eq!(result, [samp(40, Some(40))]);
    }

    #[test]
    fn parse_two_lines() {
        let result = parse_line_ranges("40,50").unwrap();
        dbg!(&result);
        assert_eq!(result, [samp(40, Some(40)), samp(50, Some(50))]);
    }

    #[test]
    fn parse_sequence() {
        let result = parse_line_ranges("40:50").unwrap();
        dbg!(&result);
        assert_eq!(result, [samp(40, Some(50))]);
    }

    #[test]
    fn parse_reversed_sequence() {
        let result = parse_line_ranges("50:40").unwrap();
        dbg!(&result);
        assert_eq!(result, [samp(40, Some(50))]);
    }

    #[test]
    fn parse_range() {
        let result = parse_line_ranges("50+40").unwrap();
        dbg!(&result);
        assert_eq!(result, [samp(50, Some(90))]);
    }

    #[test]
    fn parse_complex() {
        let result = parse_line_ranges("50+40,10:20,4").unwrap();
        dbg!(&result);
        assert_eq!(
            result,
            [samp(50, Some(90)), samp(10, Some(20)), samp(4, Some(4))]
        );

        // Border guards
        assert!(result[0].contains(55));
        assert!(result[0].contains(50));
        assert!(result[0].contains(90));
        assert!(!result[0].contains(49));
        assert!(!result[0].contains(91));
    }
}
