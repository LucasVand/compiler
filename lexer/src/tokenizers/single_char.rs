use crate::{
    token::{token::Token, token_type::TokenType},
    token_stream::TokenStream,
};

const SINGLE_CHARS: [(&str, TokenType); 13] = [
    ("(", TokenType::LPara),
    (")", TokenType::RPara),
    ("[", TokenType::LBrack),
    ("]", TokenType::RBrack),
    (";", TokenType::Semicolon),
    ("\'", TokenType::SingleQuote),
    ("\"", TokenType::DoubleQuote),
    (",", TokenType::Comma),
    (":", TokenType::Colon),
    ("=", TokenType::Equal),
    ("&", TokenType::And),
    ("|", TokenType::Or),
    ("/", TokenType::Divide),
];
pub fn tokenize(stream: &mut TokenStream) -> Option<Token> {
    for (char, token_type) in SINGLE_CHARS {
        if Some(char) == stream.token() {
            return Some(Token::new(token_type, stream.take(char).unwrap().1));
        }
    }
    return None;
}
