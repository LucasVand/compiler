use core::str;
use std::{sync::LazyLock, usize};

use regex::Regex;

use crate::{
    lexer::Lexer,
    token::{token::Token, token_type::TokenType},
    token_stream::TokenStream,
};

const DEC_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"^[0-9]+$").unwrap();
});
const HEX_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"^0[xX][0-9]+$").unwrap();
});
const BIN_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"^0[bB][0-9]+$").unwrap();
});
const CHAR_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"^'.'$").unwrap();
});
const STRING_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r#"^".*"$"#).unwrap();
});

pub fn tokenize(stream: &mut TokenStream) -> Option<Token> {
    // if there is a next and it is a seperator char
    if let Some(&next) = stream.peek() {
        if Lexer::SEPR.contains(next) {
            return create_token(stream);
        }
    } else {
        return create_token(stream);
    }
    return None;
}

fn create_token(stream: &mut TokenStream) -> Option<Token> {
    if let Some(token) = stream.token() {
        if STRING_REGEX.is_match(token) {
            // string
            if let Some((token, info)) = stream.take("literal.string") {
                return Some(Token::new(TokenType::String(token), info));
            }
        } else if CHAR_REGEX.is_match(token) {
            if let Some((token, info)) = stream.take("literal.char") {
                return Some(Token::new(
                    TokenType::Char(token.chars().nth(1).unwrap()),
                    info,
                ));
            }
        } else if BIN_REGEX.is_match(token) {
            // bin
            if let Some((token, info)) = stream.take("literal.bin") {
                return Some(Token::new(TokenType::Bin(number_str(&token, 2)), info));
            }
        } else if DEC_REGEX.is_match(token) {
            if let Some((token, info)) = stream.take("literal.dec") {
                return Some(Token::new(TokenType::Bin(number_str(&token, 10)), info));
            }
        } else if HEX_REGEX.is_match(token) {
            if let Some((token, info)) = stream.take("literal.dec") {
                return Some(Token::new(TokenType::Bin(number_str(&token, 16)), info));
            }
        }
    }
    return None;
}
fn remove_prefix(content: &str) -> &str {
    let strip = content
        .strip_prefix("0b")
        .unwrap_or(content)
        .strip_prefix("0B")
        .unwrap_or(content)
        .strip_prefix("0x")
        .unwrap_or(content)
        .strip_prefix("0X")
        .unwrap_or(content);
    return strip;
}
fn number_str(value: &str, radix: u32) -> usize {
    let num = usize::from_str_radix(remove_prefix(value), radix);

    match num {
        Ok(num) => num,
        Err(err) => panic!("Error: {}", err),
    }
}
