use std::fmt::Display;

use crate::utils::position::Position;

#[derive(Clone, Debug)]
pub struct TokenInfo {
    pub token: String,
    pub start: Position,
    pub end: Position,
    pub file_name: String,
    pub lexer_class: String,
    pub parser_class: String,
}

impl Display for TokenInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
