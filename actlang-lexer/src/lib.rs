mod lexer;
mod token;

pub use lexer::*;
pub use token::*;

#[cfg(test)]
mod tests {
    use super::{Lexer, TokenKind};

    #[test]
    fn tokenize_keywords() {
        let tokens = Lexer::tokenize("var const if else true false");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Var,
                TokenKind::Const,
                TokenKind::If,
                TokenKind::Else,
                TokenKind::True,
                TokenKind::False,
            ]
        );
    }

    #[test]
    fn tokenize_github_repository_url() {
        let tokens = Lexer::tokenize("define https://github.com/usr/mylib mlib");
        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Define,
                TokenKind::Url("https://github.com/usr/mylib".into()),
                TokenKind::Identifier("mlib".into()),
            ]
        );
    }

    #[test]
    fn tokenize_identifiers() {
        let tokens = Lexer::tokenize("x player_name value123");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Identifier("x".into()),
                TokenKind::Identifier("player_name".into()),
                TokenKind::Identifier("value123".into()),
            ]
        );
    }

    #[test]
    fn tokenize_literals() {
        let tokens = Lexer::tokenize(r#""hello" 'A' 10 3.14"#);

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::StringLiteral("hello".into()),
                TokenKind::CharLiteral('A'),
                TokenKind::IntLiteral(10),
                TokenKind::FloatLiteral(3.14),
            ]
        );
    }

    #[test]
    fn tokenize_operators() {
        let tokens = Lexer::tokenize("+ - * / % = == ! != < <= > >= && ||");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Plus,
                TokenKind::Minus,
                TokenKind::Star,
                TokenKind::Slash,
                TokenKind::Percent,
                TokenKind::Equal,
                TokenKind::EqualEqual,
                TokenKind::Bang,
                TokenKind::BangEqual,
                TokenKind::Less,
                TokenKind::LessEqual,
                TokenKind::Greater,
                TokenKind::GreaterEqual,
                TokenKind::AndAnd,
                TokenKind::OrOr,
            ]
        );
    }

    #[test]
    fn tokenize_symbols() {
        let tokens = Lexer::tokenize("( ) { } ; : , .");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::LeftParen,
                TokenKind::RightParen,
                TokenKind::LeftBrace,
                TokenKind::RightBrace,
                TokenKind::Semicolon,
                TokenKind::Colon,
                TokenKind::Comma,
                TokenKind::Dot,
            ]
        );
    }

    #[test]
    fn skip_whitespace_and_comments() {
        let tokens = Lexer::tokenize("var x = 10;\n// comment\nvar y = 20;");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::Var,
                TokenKind::Identifier("x".into()),
                TokenKind::Equal,
                TokenKind::IntLiteral(10),
                TokenKind::Semicolon,
                TokenKind::Var,
                TokenKind::Identifier("y".into()),
                TokenKind::Equal,
                TokenKind::IntLiteral(20),
                TokenKind::Semicolon,
            ]
        );
    }

    #[test]
    fn tokenize_string_escape_sequences() {
        let tokens = Lexer::tokenize(r#""hello\nworld" "quote: \"""#);

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::StringLiteral("hello\nworld".into()),
                TokenKind::StringLiteral("quote: \"".into()),
            ]
        );
    }

    #[test]
    fn tokenize_character_escape_sequences() {
        let tokens = Lexer::tokenize(r"'\n' '\\' '\''");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::CharLiteral('\n'),
                TokenKind::CharLiteral('\\'),
                TokenKind::CharLiteral('\''),
            ]
        );
    }

    #[test]
    fn tokenize_invalid_characters() {
        let tokens = Lexer::tokenize("@");

        assert!(tokens[0].is_err());
    }

    #[test]
    fn token_spans() {
        let tokens = Lexer::tokenize("var x = 10;");

        let tokens: Vec<_> = tokens.into_iter().map(|token| token.unwrap()).collect();

        assert_eq!(tokens[0].span.start, 0);
        assert_eq!(tokens[0].span.end, 3);

        assert_eq!(tokens[1].span.start, 4);
        assert_eq!(tokens[1].span.end, 5);

        assert_eq!(tokens[3].span.start, 8);
        assert_eq!(tokens[3].span.end, 10);
    }

    #[test]
    fn tokenizes_additional_keywords() {
        let tokens = Lexer::tokenize("while for in break continue fn return struct null");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::While,
                TokenKind::For,
                TokenKind::In,
                TokenKind::Break,
                TokenKind::Continue,
                TokenKind::Fn,
                TokenKind::Return,
                TokenKind::Struct,
                TokenKind::Null,
            ]
        );
    }

    #[test]
    fn tokenizes_compound_operators() {
        let tokens = Lexer::tokenize("+= -= *= /= %= ++ -- << >>");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::PlusEqual,
                TokenKind::MinusEqual,
                TokenKind::StarEqual,
                TokenKind::SlashEqual,
                TokenKind::PercentEqual,
                TokenKind::PlusPlus,
                TokenKind::MinusMinus,
                TokenKind::ShiftLeft,
                TokenKind::ShiftRight,
            ]
        );
    }

    #[test]
    fn tokenizes_bitwise_operators() {
        let tokens = Lexer::tokenize("& | ^ ~");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![
                TokenKind::And,
                TokenKind::Or,
                TokenKind::Xor,
                TokenKind::Tilde,
            ]
        );
    }

    #[test]
    fn tokenizes_array_delimiters() {
        let tokens = Lexer::tokenize("[ ]");

        let kinds: Vec<_> = tokens
            .into_iter()
            .map(|token| token.unwrap().kind)
            .collect();

        assert_eq!(
            kinds,
            vec![TokenKind::LeftBracket, TokenKind::RightBracket,]
        );
    }
}
