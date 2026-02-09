use std::{iter::Peekable, vec};

use crate::{token::token_info::TokenInfo, utils::position::Position};

#[derive(Clone, Debug)]
pub struct TokenStream {
    content: String,
    pub idx: Position,
    pub start_idx: Position,
    chars: Peekable<vec::IntoIter<char>>,
    token: Option<String>,
    pub line: usize,
}
impl TokenStream {
    pub fn new(content: String) -> TokenStream {
        let chars: Vec<char> = content.chars().collect();
        let chars_iter = chars.into_iter().peekable();
        TokenStream {
            line: 0,
            chars: chars_iter,
            content: content,
            idx: Position::ZERO,
            start_idx: Position::ZERO,
            token: None,
        }
    }
}
impl TokenStream {
    pub fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    pub fn next(&mut self) -> Option<char> {
        if let Some(next) = self.chars.next() {
            self.idx.incriment(next);
            self.token.get_or_insert(String::new()).push(next);
            return Some(next);
        }
        return None;
    }
    pub fn take(&mut self, class: &str) -> Option<(String, TokenInfo)> {
        self.start_idx = self.idx;
        if let Some(token) = self.token.take() {
            let info = TokenInfo {
                token: token.clone(),
                start: self.start_idx.clone(),
                end: self.idx.clone(),
                file_name: "idk".to_string(),
                lexer_class: class.to_string(),
                parser_class: "".to_string(),
            };
            return Some((token.trim().to_string(), info));
        }
        return None;
    }
    pub fn has_token(&self) -> bool {
        return self.token.is_some();
    }
    pub fn token(&self) -> Option<&str> {
        match &self.token {
            Some(token) => Some(token.trim()),
            None => None,
        }
    }
    pub fn peek_token(&mut self) -> Option<String> {
        if let Some(mut copy_str) = self.token.to_owned() {
            if let Some(next) = self.peek() {
                copy_str.push(*next);
                return Some(copy_str);
            }
        }
        return None;
    }
}
