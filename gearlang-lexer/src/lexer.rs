use gearlang_core::Span;
use logos::Logos;

use crate::token::{Token, TokenKind};

pub struct Lexer;

impl Lexer {
    pub fn tokenize(source: &str) -> Vec<Result<Token, Span>> {
        let mut lexer = TokenKind::lexer(source);
        let mut tokens = Vec::new();

        while let Some(result) = lexer.next() {
            let span = Span::new(lexer.span().start, lexer.span().end);

            match result {
                Ok(kind) => tokens.push(Ok(Token::new(kind, span))),
                Err(()) => tokens.push(Err(span)),
            }
        }

        tokens
    }
}
