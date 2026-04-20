#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Integer(i64),
    Float(f64),
    String(String),
    Identifier(String),
    Fn, Let, If, Else, While, For, Return, True, False,
    Plus, Minus, Star, Slash, Equal, EqualEqual, NotEqual,
    Less, LessEqual, Greater, GreaterEqual,
    LeftParen, RightParen, LeftBrace, RightBrace,
    LeftBracket, RightBracket, Semicolon, Comma, Colon, Arrow,
    Eof, Error(String),
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(token_type: TokenType, line: usize, column: usize) -> Self {
        Token { token_type, line, column }
    }
}
