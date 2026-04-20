#[cfg(test)]
mod tests {
    use sweat::lexer::Scanner;
    use sweat::lexer::TokenType;

    #[test]
    fn test_lexer_integers() {
        let mut scanner = Scanner::new("42 100");
        let token1 = scanner.next_token();
        let token2 = scanner.next_token();
        assert!(matches!(token1.token_type, TokenType::Integer(42)));
        assert!(matches!(token2.token_type, TokenType::Integer(100)));
    }

    #[test]
    fn test_lexer_keywords() {
        let mut scanner = Scanner::new("fn let if");
        let token1 = scanner.next_token();
        let token2 = scanner.next_token();
        let token3 = scanner.next_token();
        assert!(matches!(token1.token_type, TokenType::Fn));
        assert!(matches!(token2.token_type, TokenType::Let));
        assert!(matches!(token3.token_type, TokenType::If));
    }

    #[test]
    fn test_lexer_operators() {
        let mut scanner = Scanner::new("+ - * /");
        let token1 = scanner.next_token();
        let token2 = scanner.next_token();
        let token3 = scanner.next_token();
        let token4 = scanner.next_token();
        assert!(matches!(token1.token_type, TokenType::Plus));
        assert!(matches!(token2.token_type, TokenType::Minus));
        assert!(matches!(token3.token_type, TokenType::Star));
        assert!(matches!(token4.token_type, TokenType::Slash));
    }
}
