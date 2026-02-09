use std::fmt::Display;

use crate::token::{token_info::TokenInfo, token_type::TokenType};

#[derive(Clone, Debug)]
pub struct Token {
    info: TokenInfo,
    token: TokenType,
}

impl Token {
    pub fn new(token: TokenType, info: TokenInfo) -> Token {
        Token {
            info: info,
            token: token,
        }
    }
}
impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
