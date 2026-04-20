use crate::lexer::{Scanner, Token, TokenType};
use super::ast::{AstNode, Expression, Statement};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(input: &str) -> Self {
        let mut scanner = Scanner::new(input);
        let mut tokens = Vec::new();
        loop {
            let token = scanner.next_token();
            let is_eof = matches!(token.token_type, TokenType::Eof);
            tokens.push(token);
            if is_eof { break; }
        }
        Parser { tokens, position: 0 }
    }

    pub fn parse(&mut self) -> Result<AstNode, String> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }
        Ok(AstNode::Program(statements))
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        match &self.peek().token_type {
            TokenType::Let => self.parse_let(),
            TokenType::Fn => self.parse_function(),
            TokenType::If => self.parse_if(),
            TokenType::While => self.parse_while(),
            TokenType::Return => self.parse_return(),
            _ => {
                let expr = self.parse_expression()?;
                self.consume_semicolon();
                Ok(Statement::Expression(expr))
            }
        }
    }

    fn parse_let(&mut self) -> Result<Statement, String> {
        self.advance();
        let name = self.parse_identifier()?;
        self.expect(TokenType::Equal)?;
        let expr = self.parse_expression()?;
        self.consume_semicolon();
        Ok(Statement::Let { name, expr })
    }

    fn parse_function(&mut self) -> Result<Statement, String> {
        self.advance();
        let name = self.parse_identifier()?;
        self.expect(TokenType::LeftParen)?;
        let params = self.parse_parameters()?;
        self.expect(TokenType::RightParen)?;
        self.expect(TokenType::LeftBrace)?;
        let mut body = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightBrace) && !self.is_at_end() {
            body.push(self.parse_statement()?);
        }
        self.expect(TokenType::RightBrace)?;
        Ok(Statement::FunctionDef { name, params, body })
    }

    fn parse_if(&mut self) -> Result<Statement, String> {
        self.advance();
        let condition = self.parse_expression()?;
        self.expect(TokenType::LeftBrace)?;
        let mut then_body = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightBrace) && !self.is_at_end() {
            then_body.push(self.parse_statement()?);
        }
        self.expect(TokenType::RightBrace)?;
        let else_body = if matches!(self.peek().token_type, TokenType::Else) {
            self.advance();
            self.expect(TokenType::LeftBrace)?;
            let mut else_stmts = Vec::new();
            while !matches!(self.peek().token_type, TokenType::RightBrace) && !self.is_at_end() {
                else_stmts.push(self.parse_statement()?);
            }
            self.expect(TokenType::RightBrace)?;
            Some(else_stmts)
        } else { None };
        Ok(Statement::If { condition, then_body, else_body })
    }

    fn parse_while(&mut self) -> Result<Statement, String> {
        self.advance();
        let condition = self.parse_expression()?;
        self.expect(TokenType::LeftBrace)?;
        let mut body = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightBrace) && !self.is_at_end() {
            body.push(self.parse_statement()?);
        }
        self.expect(TokenType::RightBrace)?;
        Ok(Statement::While { condition, body })
    }

    fn parse_return(&mut self) -> Result<Statement, String> {
        self.advance();
        let expr = if matches!(self.peek().token_type, TokenType::Semicolon) { None } else { Some(self.parse_expression()?) };
        self.consume_semicolon();
        Ok(Statement::Return(expr))
    }

    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_binary_op()
    }

    fn parse_binary_op(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_primary()?;
        while self.is_operator() {
            let op = match &self.peek().token_type {
                TokenType::Plus => "+",
                TokenType::Minus => "-",
                TokenType::Star => "*",
                TokenType::Slash => "/",
                TokenType::Less => "<",
                TokenType::LessEqual => "<=",
                TokenType::Greater => ">",
                TokenType::GreaterEqual => ">=",
                TokenType::EqualEqual => "==",
                TokenType::NotEqual => "!=",
                _ => break,
            };
            self.advance();
            let right = self.parse_primary()?;
            left = Expression::BinaryOp { left: Box::new(left), op: op.to_string(), right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        match &self.peek().token_type {
            TokenType::Integer(n) => { let val = *n; self.advance(); Ok(Expression::Integer(val)) }
            TokenType::Float(f) => { let val = *f; self.advance(); Ok(Expression::Float(val)) }
            TokenType::String(s) => { let val = s.clone(); self.advance(); Ok(Expression::String(val)) }
            TokenType::True => { self.advance(); Ok(Expression::Boolean(true)) }
            TokenType::False => { self.advance(); Ok(Expression::Boolean(false)) }
            TokenType::Identifier(name) => {
                let id = name.clone();
                self.advance();
                if matches!(self.peek().token_type, TokenType::LeftParen) {
                    self.advance();
                    let args = self.parse_arguments()?;
                    self.expect(TokenType::RightParen)?;
                    Ok(Expression::Call { name: id, args })
                } else {
                    Ok(Expression::Identifier(id))
                }
            }
            TokenType::LeftParen => { self.advance(); let expr = self.parse_expression()?; self.expect(TokenType::RightParen)?; Ok(expr) }
            TokenType::LeftBracket => { self.advance(); let elements = self.parse_array_elements()?; self.expect(TokenType::RightBracket)?; Ok(Expression::Array(elements)) }
            _ => Err(format!("Unexpected token: {:?}", self.peek())),
        }
    }

    fn parse_identifier(&mut self) -> Result<String, String> {
        match &self.peek().token_type {
            TokenType::Identifier(name) => { let id = name.clone(); self.advance(); Ok(id) }
            _ => Err("Expected identifier".to_string()),
        }
    }

    fn parse_parameters(&mut self) -> Result<Vec<String>, String> {
        let mut params = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightParen) && !self.is_at_end() {
            params.push(self.parse_identifier()?);
            if matches!(self.peek().token_type, TokenType::Comma) { self.advance(); }
        }
        Ok(params)
    }

    fn parse_arguments(&mut self) -> Result<Vec<Expression>, String> {
        let mut args = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightParen) && !self.is_at_end() {
            args.push(self.parse_expression()?);
            if matches!(self.peek().token_type, TokenType::Comma) { self.advance(); }
        }
        Ok(args)
    }

    fn parse_array_elements(&mut self) -> Result<Vec<Expression>, String> {
        let mut elements = Vec::new();
        while !matches!(self.peek().token_type, TokenType::RightBracket) && !self.is_at_end() {
            elements.push(self.parse_expression()?);
            if matches!(self.peek().token_type, TokenType::Comma) { self.advance(); }
        }
        Ok(elements)
    }

    fn is_operator(&self) -> bool {
        matches!(self.peek().token_type, TokenType::Plus | TokenType::Minus | TokenType::Star | TokenType::Slash | TokenType::Less | TokenType::LessEqual | TokenType::Greater | TokenType::GreaterEqual | TokenType::EqualEqual | TokenType::NotEqual)
    }

    fn peek(&self) -> Token { self.tokens[self.position].clone() }
    fn advance(&mut self) { if !self.is_at_end() { self.position += 1; } }
    fn is_at_end(&self) -> bool { matches!(self.peek().token_type, TokenType::Eof) }
    fn expect(&mut self, token_type: TokenType) -> Result<(), String> {
        if std::mem::discriminant(&self.peek().token_type) == std::mem::discriminant(&token_type) {
            self.advance();
            Ok(())
        } else {
            Err(format!("Expected {:?}, got {:?}", token_type, self.peek().token_type))
        }
    }
    fn consume_semicolon(&mut self) {
        if matches!(self.peek().token_type, TokenType::Semicolon) { self.advance(); }
    }
}
