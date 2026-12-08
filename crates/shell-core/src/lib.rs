#![no_std]

//! Allocation-free command-line parsing for the native KolibriX shell.
//! This crate parses commands only; filesystem and process operations are
//! supplied later by kernel services.

pub const MAX_TOKENS: usize = 9;
pub const TOKEN_CAPACITY: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    Empty,
    TooManyTokens,
    TokenTooLong,
    UnclosedQuote,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandLine {
    tokens: [[u8; TOKEN_CAPACITY]; MAX_TOKENS],
    lengths: [u8; MAX_TOKENS],
    count: u8,
}

impl CommandLine {
    pub const fn new() -> Self {
        Self {
            tokens: [[0; TOKEN_CAPACITY]; MAX_TOKENS],
            lengths: [0; MAX_TOKENS],
            count: 0,
        }
    }

    pub fn command(&self) -> Option<&str> {
        self.token(0)
    }

    pub fn argument_count(&self) -> usize {
        self.count.saturating_sub(1) as usize
    }

    pub fn argument(&self, index: usize) -> Option<&str> {
        self.token(index + 1)
    }

    pub fn token(&self, index: usize) -> Option<&str> {
        if index >= self.count as usize {
            return None;
        }
        let length = self.lengths[index] as usize;
        core::str::from_utf8(&self.tokens[index][..length]).ok()
    }

    fn push_byte(&mut self, token: usize, byte: u8) -> Result<(), ParseError> {
        let length = self.lengths[token] as usize;
        if length >= TOKEN_CAPACITY {
            return Err(ParseError::TokenTooLong);
        }
        self.tokens[token][length] = byte;
        self.lengths[token] += 1;
        Ok(())
    }
}

impl Default for CommandLine {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse a shell command without heap allocation.
///
/// Supports whitespace-separated arguments and single/double quoted text.
/// A backslash escapes the next byte inside double quotes.
pub fn parse(input: &str) -> Result<CommandLine, ParseError> {
    let bytes = input.as_bytes();
    let mut result = CommandLine::new();
    let mut index = 0;
    let mut token_index: Option<usize> = None;
    let mut quote: Option<u8> = None;

    while index < bytes.len() {
        let byte = bytes[index];

        if let Some(delimiter) = quote {
            if delimiter == b'"' && byte == b'\\' && index + 1 < bytes.len() {
                index += 1;
                let current = token_index.ok_or(ParseError::Empty)?;
                result.push_byte(current, bytes[index])?;
            } else if byte == delimiter {
                quote = None;
            } else {
                let current = token_index.ok_or(ParseError::Empty)?;
                result.push_byte(current, byte)?;
            }
        } else if byte == b'\'' || byte == b'"' {
            if token_index.is_none() {
                token_index = Some(start_token(&mut result)?);
            }
            quote = Some(byte);
        } else if byte.is_ascii_whitespace() {
            token_index = None;
        } else {
            if token_index.is_none() {
                token_index = Some(start_token(&mut result)?);
            }
            let current = token_index.ok_or(ParseError::Empty)?;
            result.push_byte(current, byte)?;
        }

        index += 1;
    }

    if quote.is_some() {
        return Err(ParseError::UnclosedQuote);
    }
    if result.count == 0 {
        return Err(ParseError::Empty);
    }

    for token in 0..result.count as usize {
        result.token(token).ok_or(ParseError::TokenTooLong)?;
    }
    Ok(result)
}

fn start_token(result: &mut CommandLine) -> Result<usize, ParseError> {
    if result.count as usize >= MAX_TOKENS {
        return Err(ParseError::TooManyTokens);
    }
    let index = result.count as usize;
    result.count += 1;
    Ok(index)
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_command_and_arguments() {
        let line = parse("mkdir projects new-folder").unwrap();
        assert_eq!(line.command(), Some("mkdir"));
        assert_eq!(line.argument_count(), 2);
        assert_eq!(line.argument(0), Some("projects"));
        assert_eq!(line.argument(1), Some("new-folder"));
    }

    #[test]
    fn preserves_quoted_spaces_and_unicode() {
        let line = parse("echo \"Привіт, світ\"").unwrap();
        assert_eq!(line.command(), Some("echo"));
        assert_eq!(line.argument(0), Some("Привіт, світ"));
    }

    #[test]
    fn accepts_empty_quoted_argument() {
        let line = parse("echo ''").unwrap();
        assert_eq!(line.argument_count(), 1);
        assert_eq!(line.argument(0), Some(""));
    }

    #[test]
    fn reports_unclosed_quote() {
        assert_eq!(parse("echo \"hello"), Err(ParseError::UnclosedQuote));
    }

    #[test]
    fn reports_empty_input() {
        assert_eq!(parse("   "), Err(ParseError::Empty));
    }

    #[test]
    fn reports_too_many_tokens() {
        assert_eq!(
            parse("a b c d e f g h i j"),
            Err(ParseError::TooManyTokens)
        );
    }

    #[test]
    fn reports_token_that_exceeds_fixed_capacity() {
        let long_token = "x".repeat(TOKEN_CAPACITY + 1);
        assert_eq!(parse(&long_token), Err(ParseError::TokenTooLong));
    }

    #[test]
    fn supports_escaped_quote_inside_double_quotes() {
        let line = parse("echo \\"say \\\\"hello\\\\"\\"").unwrap();
        assert_eq!(line.argument(0), Some("say \\"hello\\""));
    }
}
