use std::sync::LazyLock;

use regex::Regex;

use crate::{
    lexer::Lexer,
    token::{token::Token, token_type::TokenType},
    token_stream::TokenStream,
};

const IDENT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    return Regex::new(r"[a-zA-Z_][a-zA-Z0-9_]*").unwrap();
});

pub fn tokenize(stream: &mut TokenStream) -> Option<Token> {
    if let Some(next) = stream.peek() {
        if Lexer::SEPR.contains(*next) {
            if let Some(token) = stream.token() {
                if IDENT_REGEX.is_match(token) {
                    let (token, info) = stream.take("identifier").unwrap();
                    return Some(Token::new(TokenType::Identifier(token), info));
                }
            }
        }
    }
    return None;
}
