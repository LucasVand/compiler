use std::fmt::Display;

#[derive(Clone, Debug)]
pub enum TokenType {
    // puncuation
    LBrack,
    RBrack,
    LPara,
    RPara,
    Semicolon,
    Comma,
    Plus,
    Minus,
    Equal,
    Colon,
    SingleQuote,
    DoubleQuote,
    Or,
    And,
    Divide,

    // keywords
    KeywordLet,
    KeywordMut,
    KeywordIf,
    KeywordWhile,
    KeywordFor,
    KeywordReturn,

    // literals
    Decimal(usize),
    Hex(usize),
    Bin(usize),
    Char(char),
    String(String),

    Identifier(String),
}

impl Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
