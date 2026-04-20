use super::{Token, TokenType};

pub struct Scanner {
    input: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Scanner {
    pub fn new(input: &str) -> Self {
        Scanner {
            input: input.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        if self.position >= self.input.len() {
            return Token::new(TokenType::Eof, self.line, self.column);
        }

        let ch = self.input[self.position];
        let line = self.line;
        let column = self.column;

        match ch {
            '+' => { self.advance(); Token::new(TokenType::Plus, line, column) }
            '-' => {
                self.advance();
                if self.peek() == Some('>') {
                    self.advance();
                    Token::new(TokenType::Arrow, line, column)
                } else {
                    Token::new(TokenType::Minus, line, column)
                }
            }
            '*' => { self.advance(); Token::new(TokenType::Star, line, column) }
            '/' => { self.advance(); Token::new(TokenType::Slash, line, column) }
            '(' => { self.advance(); Token::new(TokenType::LeftParen, line, column) }
            ')' => { self.advance(); Token::new(TokenType::RightParen, line, column) }
            '{' => { self.advance(); Token::new(TokenType::LeftBrace, line, column) }
            '}' => { self.advance(); Token::new(TokenType::RightBrace, line, column) }
            '[' => { self.advance(); Token::new(TokenType::LeftBracket, line, column) }
            ']' => { self.advance(); Token::new(TokenType::RightBracket, line, column) }
            ';' => { self.advance(); Token::new(TokenType::Semicolon, line, column) }
            ',' => { self.advance(); Token::new(TokenType::Comma, line, column) }
            ':' => { self.advance(); Token::new(TokenType::Colon, line, column) }
            '=' => {
                self.advance();
                if self.peek() == Some('=') {
                    self.advance();
                    Token::new(TokenType::EqualEqual, line, column)
                } else {
                    Token::new(TokenType::Equal, line, column)
                }
            }
            '<' => {
                self.advance();
                if self.peek() == Some('=') {
                    self.advance();
                    Token::new(TokenType::LessEqual, line, column)
                } else {
                    Token::new(TokenType::Less, line, column)
                }
            }
            '>' => {
                self.advance();
                if self.peek() == Some('=') {
                    self.advance();
                    Token::new(TokenType::GreaterEqual, line, column)
                } else {
                    Token::new(TokenType::Greater, line, column)
                }
            }
            '"' => self.read_string(line, column),
            _ if ch.is_alphabetic() || ch == '_' => self.read_identifier(line, column),
            _ if ch.is_numeric() => self.read_number(line, column),
            _ => { self.advance(); Token::new(TokenType::Error(format!("Unexpected: {}", ch)), line, column) }
        }
    }

    fn read_identifier(&mut self, line: usize, column: usize) -> Token {
        let mut ident = String::new();
        while self.position < self.input.len() && (self.input[self.position].is_alphanumeric() || self.input[self.position] == '_') {
            ident.push(self.input[self.position]);
            self.advance();
        }
        let token_type = match ident.as_str() {
            "fn" => TokenType::Fn,
            "let" => TokenType::Let,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            "for" => TokenType::For,
            "return" => TokenType::Return,
            "true" => TokenType::True,
            "false" => TokenType::False,
            _ => TokenType::Identifier(ident),
        };
        Token::new(token_type, line, column)
    }

    fn read_number(&mut self, line: usize, column: usize) -> Token {
        let mut num_str = String::new();
        while self.position < self.input.len() && self.input[self.position].is_numeric() {
            num_str.push(self.input[self.position]);
            self.advance();
        }
        if self.peek() == Some('.') {
            num_str.push('.');
            self.advance();
            while self.position < self.input.len() && self.input[self.position].is_numeric() {
                num_str.push(self.input[self.position]);
                self.advance();
            }
            let float_val = num_str.parse::<f64>().unwrap_or(0.0);
            Token::new(TokenType::Float(float_val), line, column)
        } else {
            let int_val = num_str.parse::<i64>().unwrap_or(0);
            Token::new(TokenType::Integer(int_val), line, column)
        }
    }

    fn read_string(&mut self, line: usize, column: usize) -> Token {
        self.advance();
        let mut string = String::new();
        while self.position < self.input.len() && self.input[self.position] != '"' {
            string.push(self.input[self.position]);
            self.advance();
        }
        if self.position < self.input.len() {
            self.advance();
        }
        Token::new(TokenType::String(string), line, column)
    }

    fn skip_whitespace(&mut self) {
        while self.position < self.input.len() && self.input[self.position].is_whitespace() {
            if self.input[self.position] == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            self.position += 1;
        }
    }

    fn advance(&mut self) {
        if self.position < self.input.len() {
            if self.input[self.position] == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            self.position += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        if self.position < self.input.len() {
            Some(self.input[self.position])
        } else {
            None
        }
    }
}
