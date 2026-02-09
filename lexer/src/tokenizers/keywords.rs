use crate::{
    lexer::Lexer,
    token::{token::Token, token_type::TokenType},
    token_stream::TokenStream,
};

const KEYWORD_LIST: [(&str, TokenType); 6] = [
    ("if", TokenType::KeywordIf),
    ("for", TokenType::KeywordFor),
    ("return", TokenType::KeywordReturn),
    ("while", TokenType::KeywordWhile),
    ("let", TokenType::KeywordLet),
    ("mut", TokenType::KeywordMut),
];

pub fn tokenize(stream: &mut TokenStream) -> Option<Token> {
    if let Some(next) = stream.peek() {
        if !Lexer::SEPR.contains(*next) {
            return None;
        }

        for (key, value) in KEYWORD_LIST {
            if stream.token() == Some(key) {
                return Some(Token::new(value, stream.take(key).unwrap().1));
            }
        }
    }
    return None;
}
