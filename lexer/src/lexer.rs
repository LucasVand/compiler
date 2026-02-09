use crate::{
    token::token::Token,
    token_stream::TokenStream,
    tokenizers::{identifiers, keywords, literals, single_char},
};

pub fn lex_contents(contents: String) -> Vec<Token> {
    return Lexer::lex(contents);
}

pub struct Lexer {
    stream: TokenStream,
}

impl Lexer {
    pub const SEPR: &str = "()[],. \n;+-=/&|";
    const TOKENIZE_FUNCTIONS: [fn(&mut TokenStream) -> Option<Token>; 4] = [
        literals::tokenize,
        keywords::tokenize,
        single_char::tokenize,
        identifiers::tokenize,
    ];
    pub fn lex(contents: String) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut lex = Lexer {
            stream: TokenStream::new(contents),
        };

        while let Some(token) = lex.get_token() {
            tokens.push(token);
        }

        return tokens;
    }

    fn get_token(&mut self) -> Option<Token> {
        while self.stream.peek() != None {
            for func in Self::TOKENIZE_FUNCTIONS {
                if let Some(token) = func(&mut self.stream) {
                    return Some(token);
                }
            }
            self.stream.next();
        }
        return None;
    }
}
