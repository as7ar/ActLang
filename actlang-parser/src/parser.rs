use actlang_core::Span;
use actlang_lexer::{Token, TokenKind};

use crate::MatchArm;
use crate::ast::{
    BinaryOperator, Expression, ExpressionKind, FunctionParameter, Literal, Program, Statement,
    StatementKind, StructField, TypeName, UnaryOperator,
};

#[derive(Debug, Clone, PartialEq)]
pub struct ParserError {
    pub message: String,
    pub span: Span,
}

pub struct Parser<'a> {
    tokens: &'a [Token],
    current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(tokens: &'a [Token]) -> Result<Program, ParserError> {
        Self::new(tokens).parse_program()
    }

    pub fn parse_program(mut self) -> Result<Program, ParserError> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }

        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        if self.match_token(&TokenKind::Import) {
            return self.parse_import_statement();
        }

        if self.match_token(&TokenKind::Define) {
            return self.parse_define_statement();
        }

        if self.match_token(&TokenKind::Var) {
            let start = self.previous_span();
            return self.parse_variable_declaration(false, start);
        }

        if self.match_token(&TokenKind::Const) {
            let start = self.previous_span();

            self.consume(&TokenKind::Var, "Expected 'var' after 'const'")?;

            return self.parse_variable_declaration(true, start);
        }

        if self.match_token(&TokenKind::If) {
            return self.parse_if_statement();
        }

        if self.match_token(&TokenKind::Match) {
            return self.parse_switch_statement();
        }

        if self.match_token(&TokenKind::While) {
            return self.parse_while_statement();
        }

        if self.match_token(&TokenKind::For) {
            return self.parse_for_statement();
        }

        if self.match_token(&TokenKind::Fn) {
            return self.parse_function_statement();
        }

        if self.match_token(&TokenKind::Struct) {
            return self.parse_struct_statement();
        }

        if self.match_token(&TokenKind::Return) {
            let start = self.previous_span();
            let value = if self.check(&TokenKind::Semicolon) {
                None
            } else {
                Some(self.parse_expression(0)?)
            };
            let end = self
                .consume(&TokenKind::Semicolon, "Expected ';' after return")?
                .span;
            return Ok(Statement {
                kind: StatementKind::Return(value),
                span: Span::new(start.start, end.end),
            });
        }

        if self.match_token(&TokenKind::Break) {
            let start = self.previous_span();
            let end = self
                .consume(&TokenKind::Semicolon, "Expected ';' after break")?
                .span;
            return Ok(Statement {
                kind: StatementKind::Break,
                span: Span::new(start.start, end.end),
            });
        }

        if self.match_token(&TokenKind::Continue) {
            let start = self.previous_span();
            let end = self
                .consume(&TokenKind::Semicolon, "Expected ';' after continue")?
                .span;
            return Ok(Statement {
                kind: StatementKind::Continue,
                span: Span::new(start.start, end.end),
            });
        }

        if self.match_token(&TokenKind::LeftBrace) {
            return self.parse_block_statement();
        }

        self.parse_expression_statement()
    }

    fn parse_struct_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let name = self.consume_identifier("Expected struct name")?;

        self.consume(&TokenKind::LeftBrace, "Expected '{' after struct name")?;

        let mut fields = Vec::new();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(self.error("Expected '}' after struct fields"));
            }

            let field_name = self.consume_identifier("Expected field name")?;
            self.consume(&TokenKind::Colon, "Expected ':' after field name")?;

            let ty = self.parse_type()?;

            fields.push(StructField {
                name: field_name,
                ty,
            });

            if self.match_token(&TokenKind::Comma) || self.match_token(&TokenKind::Semicolon) {
                continue;
            }

            if !self.check(&TokenKind::RightBrace) {
                return Err(self.error("Expected ',' or ';' after struct field"));
            }
        }

        let end = self
            .consume(&TokenKind::RightBrace, "Expected '}' after struct fields")?
            .span;

        Ok(Statement {
            kind: StatementKind::Struct { name, fields },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_function_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let name = self.consume_identifier("Expected function name")?;
        self.consume(&TokenKind::LeftParen, "Expected '(' after function name")?;
        let mut parameters = Vec::new();
        if !self.check(&TokenKind::RightParen) {
            loop {
                let parameter_name = self.consume_identifier("Expected parameter name")?;
                let ty = if self.match_token(&TokenKind::Colon) {
                    Some(self.parse_type()?)
                } else {
                    None
                };
                parameters.push(FunctionParameter {
                    name: parameter_name,
                    ty,
                });
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.consume(&TokenKind::RightParen, "Expected ')' after parameters")?;
        let return_type = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = Box::new(self.parse_required_block()?);
        Ok(Statement {
            span: Span::new(start.start, body.span.end),
            kind: StatementKind::Function {
                name,
                parameters,
                return_type,
                body,
            },
        })
    }

    fn parse_for_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let name = self.consume_identifier("Expected loop variable after 'for'")?;
        self.consume(&TokenKind::In, "Expected 'in' after loop variable")?;
        let iterable = self.parse_expression(0)?;
        let body = Box::new(self.parse_required_block()?);
        Ok(Statement {
            span: Span::new(start.start, body.span.end),
            kind: StatementKind::For {
                name,
                iterable,
                body,
            },
        })
    }

    fn parse_while_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let condition = self.parse_expression(0)?;
        let body = Box::new(self.parse_required_block()?);
        Ok(Statement {
            span: Span::new(start.start, body.span.end),
            kind: StatementKind::While { condition, body },
        })
    }

    fn parse_switch_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let value = self.parse_expression(0)?;

        self.consume(
            &TokenKind::LeftBrace,
            "Expected '{' after switch expression",
        )?;

        let mut arms = Vec::new();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(self.error("Expected '}' after switch arms"));
            }

            let pattern = if matches!(
                self.peek().map(|token| &token.kind),
                Some(TokenKind::Identifier(name)) if name == "_"
            ) {
                self.advance();
                None
            } else {
                Some(self.parse_expression(0)?)
            };

            self.consume(&TokenKind::FatArrow, "Expected '->' after switch pattern")?;

            let body = if self.check(&TokenKind::LeftBrace) {
                self.advance();
                self.parse_block_statement()?
            } else {
                let expression = self.parse_expression(0)?;

                let end = if self.match_token(&TokenKind::Semicolon) {
                    self.previous_span()
                } else {
                    expression.span
                };

                Statement {
                    kind: StatementKind::Expression(expression),
                    span: end,
                }
            };

            arms.push(MatchArm { pattern, body });

            if !self.match_token(&TokenKind::Comma) {
                break;
            }
        }

        let end = self
            .consume(&TokenKind::RightBrace, "Expected '}' after switch arms")?
            .span;

        Ok(Statement {
            kind: StatementKind::Match { value, arms },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_import_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let mut path = Vec::new();
        if self.match_token(&TokenKind::Dot) {
            path.push(".".into());
            if self.match_token(&TokenKind::Dot) {
                path.push("..".into());
            }
            self.consume(&TokenKind::Slash, "Expected '/' after relative path prefix")?;
            path.push(self.consume_identifier("Expected path after relative path prefix")?);
        } else {
            path.push(self.consume_identifier("Expected module name")?);
        }
        loop {
            if self.match_token(&TokenKind::Slash) {
                path.push(self.consume_identifier("Expected path segment after '/'")?);
            } else if self.match_token(&TokenKind::Dot) {
                path.push(self.consume_identifier("Expected module name after '.'")?);
            } else {
                break;
            }
        }
        let alias = if self.match_token(&TokenKind::As) {
            Some(self.consume_identifier("Expected alias name")?)
        } else {
            None
        };
        if self.check(&TokenKind::Semicolon) {
            self.advance();
        }
        let end = self.previous_span();
        Ok(Statement {
            kind: StatementKind::Import { path, alias },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_define_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let token = self
            .advance()
            .ok_or_else(|| self.error("Expected Git repository URL"))?;
        let url = match token.kind {
            TokenKind::Url(url) | TokenKind::StringLiteral(url) => url,
            _ => {
                return Err(ParserError {
                    message: "Expected an HTTP(S) repository URL".into(),
                    span: token.span,
                });
            }
        };
        let alias = self.consume_identifier("Expected repository alias")?;
        if self.check(&TokenKind::Semicolon) {
            self.advance();
        }
        let end = self.previous_span();
        Ok(Statement {
            kind: StatementKind::Define { url, alias },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_variable_declaration(
        &mut self,
        is_const: bool,
        start: Span,
    ) -> Result<Statement, ParserError> {
        let name = self.consume_identifier("Expected variable name")?;

        let ty = if self.match_token(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };

        let initializer = if self.match_token(&TokenKind::Equal) {
            Some(self.parse_expression(0)?)
        } else {
            None
        };

        let end = self.consume(
            &TokenKind::Semicolon,
            "Expected ';' after variable declaration",
        )?;

        Ok(Statement {
            kind: StatementKind::VariableDeclaration {
                name,
                ty,
                initializer,
                is_const,
            },
            span: Span::new(start.start, end.span.end),
        })
    }

    fn parse_type(&mut self) -> Result<TypeName, ParserError> {
        let token = self.advance().ok_or_else(|| self.error("Expected type"))?;

        match token.kind {
            TokenKind::Int => Ok(TypeName::Int),
            TokenKind::Float => Ok(TypeName::Float),
            TokenKind::Bool => Ok(TypeName::Bool),
            TokenKind::String => Ok(TypeName::String),
            TokenKind::Char => Ok(TypeName::Char),
            TokenKind::Identifier(name) => match name.as_str() {
                "Int" => Ok(TypeName::Int),
                "Float" => Ok(TypeName::Float),
                "Bool" => Ok(TypeName::Bool),
                "String" => Ok(TypeName::String),
                "Char" => Ok(TypeName::Char),
                _ => Ok(TypeName::Custom(name)),
            },
            _ => Err(ParserError {
                message: "Expected type".into(),
                span: token.span,
            }),
        }
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();

        let condition = self.parse_expression(0)?;

        let then_branch = Box::new(self.parse_required_block()?);

        let else_branch = if self.match_token(&TokenKind::Else) {
            if self.match_token(&TokenKind::If) {
                Some(Box::new(self.parse_if_statement()?))
            } else {
                Some(Box::new(self.parse_required_block()?))
            }
        } else {
            None
        };

        let end = else_branch
            .as_ref()
            .map_or(then_branch.span, |branch| branch.span);

        Ok(Statement {
            kind: StatementKind::If {
                condition,
                then_branch,
                else_branch,
            },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_required_block(&mut self) -> Result<Statement, ParserError> {
        self.consume(&TokenKind::LeftBrace, "Expected '{' before block")?;
        self.parse_block_statement()
    }

    fn parse_block_statement(&mut self) -> Result<Statement, ParserError> {
        let start = self.previous_span();
        let mut statements = Vec::new();

        while !self.check(&TokenKind::RightBrace) && !self.is_at_end() {
            statements.push(self.parse_statement()?);
        }

        let end = self
            .consume(&TokenKind::RightBrace, "Expected '}' after block")?
            .span;

        Ok(Statement {
            kind: StatementKind::Block(statements),
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParserError> {
        let expression = self.parse_expression(0)?;

        let end = self
            .consume(&TokenKind::Semicolon, "Expected ';' after expression")?
            .span;

        Ok(Statement {
            span: Span::new(expression.span.start, end.end),
            kind: StatementKind::Expression(expression),
        })
    }

    fn parse_expression(&mut self, min_precedence: u8) -> Result<Expression, ParserError> {
        let mut left = self.parse_prefix()?;

        loop {
            if self.check(&TokenKind::LeftBracket) {
                if 12 < min_precedence {
                    break;
                }
                self.advance();
                let index = self.parse_expression(0)?;
                let end = self
                    .consume(&TokenKind::RightBracket, "Expected ']' after index")?
                    .span;
                left = Expression {
                    span: Span::new(left.span.start, end.end),
                    kind: ExpressionKind::Index {
                        object: Box::new(left),
                        index: Box::new(index),
                    },
                };
                continue;
            }

            if self.check(&TokenKind::LeftParen) {
                if 12 < min_precedence {
                    break;
                }

                left = self.parse_call(left)?;
                continue;
            }

            if self.check(&TokenKind::Dot) {
                if 12 < min_precedence {
                    break;
                }

                left = self.parse_member_expression(left)?;
                continue;
            }

            if let Some(operator) = self.current_compound_operator() {
                if 1 < min_precedence {
                    break;
                }
                self.advance();
                let target = left.clone();
                let right = self.parse_expression(1)?;
                let span = Span::new(left.span.start, right.span.end);
                let value = Expression {
                    kind: ExpressionKind::Binary {
                        left: Box::new(target.clone()),
                        operator,
                        right: Box::new(right),
                    },
                    span,
                };
                left = Self::make_assignment(target, value, span)?;
                continue;
            }

            if self.check(&TokenKind::PlusPlus) || self.check(&TokenKind::MinusMinus) {
                let operator = if self.match_token(&TokenKind::PlusPlus) {
                    BinaryOperator::Add
                } else {
                    self.advance();
                    BinaryOperator::Subtract
                };
                let target = left.clone();
                let one = Expression {
                    kind: ExpressionKind::Literal(Literal::Integer(1)),
                    span: self.previous_span(),
                };
                let span = Span::new(left.span.start, one.span.end);
                let value = Expression {
                    kind: ExpressionKind::Binary {
                        left: Box::new(target.clone()),
                        operator,
                        right: Box::new(one),
                    },
                    span,
                };
                left = Self::make_assignment(target, value, span)?;
                continue;
            }

            let Some((operator, precedence)) = self.current_binary_operator() else {
                break;
            };

            if precedence < min_precedence {
                break;
            }

            self.advance();

            if operator == BinaryOperator::Assign {
                let target = left.kind.clone();
                let value = self.parse_expression(precedence)?;
                let span = Span::new(left.span.start, value.span.end);

                left = match target {
                    ExpressionKind::Identifier(name) => Expression {
                        kind: ExpressionKind::Assignment {
                            name,
                            value: Box::new(value),
                        },
                        span,
                    },
                    ExpressionKind::Member { object, name } => Expression {
                        kind: ExpressionKind::MemberAssignment {
                            object,
                            name,
                            value: Box::new(value),
                        },
                        span,
                    },
                    ExpressionKind::Index { object, index } => Expression {
                        kind: ExpressionKind::IndexAssignment {
                            object,
                            index,
                            value: Box::new(value),
                        },
                        span,
                    },
                    _ => {
                        return Err(ParserError {
                            message: "Invalid assignment target".into(),
                            span: left.span,
                        });
                    }
                };

                continue;
            }

            let right = self.parse_expression(precedence + 1)?;
            let span = Span::new(left.span.start, right.span.end);

            left = Expression {
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                },
                span,
            };
        }

        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expression, ParserError> {
        let token = self
            .advance()
            .ok_or_else(|| self.error("Expected expression"))?;

        match token.kind {
            TokenKind::IntLiteral(value) => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Integer(value)),
                span: token.span,
            }),

            TokenKind::FloatLiteral(value) => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Float(value)),
                span: token.span,
            }),

            TokenKind::StringLiteral(value) => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::String(value)),
                span: token.span,
            }),

            TokenKind::CharLiteral(value) => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Character(value)),
                span: token.span,
            }),

            TokenKind::True => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Boolean(true)),
                span: token.span,
            }),

            TokenKind::False => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Boolean(false)),
                span: token.span,
            }),

            TokenKind::Null => Ok(Expression {
                kind: ExpressionKind::Literal(Literal::Null),
                span: token.span,
            }),

            TokenKind::Identifier(name) => {
                let is_struct_literal = self.check(&TokenKind::LeftBrace)
                    && matches!(
                        self.tokens.get(self.current + 1).map(|token| &token.kind),
                        Some(TokenKind::RightBrace)
                    )
                    || self.check(&TokenKind::LeftBrace)
                        && matches!(
                            (
                                self.tokens.get(self.current + 1).map(|token| &token.kind),
                                self.tokens.get(self.current + 2).map(|token| &token.kind),
                            ),
                            (Some(TokenKind::Identifier(_)), Some(TokenKind::Colon))
                        );

                if is_struct_literal {
                    return self.parse_struct_literal(name, token.span);
                }

                Ok(Expression {
                    kind: ExpressionKind::Identifier(name),
                    span: token.span,
                })
            }

            TokenKind::PlusPlus | TokenKind::MinusMinus => {
                let operator = if matches!(&self.tokens[self.current - 1].kind, TokenKind::PlusPlus)
                {
                    BinaryOperator::Add
                } else {
                    BinaryOperator::Subtract
                };
                let target = self.parse_expression(12)?;
                let one = Expression {
                    kind: ExpressionKind::Literal(Literal::Integer(1)),
                    span: token.span,
                };
                let span = Span::new(token.span.start, target.span.end);
                let value = Expression {
                    kind: ExpressionKind::Binary {
                        left: Box::new(target.clone()),
                        operator,
                        right: Box::new(one),
                    },
                    span,
                };
                Self::make_assignment(target, value, span)
            }

            TokenKind::Minus | TokenKind::Bang | TokenKind::Tilde => {
                let operator = match token.kind {
                    TokenKind::Minus => UnaryOperator::Negate,
                    TokenKind::Bang => UnaryOperator::Not,
                    TokenKind::Tilde => UnaryOperator::BitNot,
                    _ => unreachable!(),
                };

                let operand = self.parse_expression(12)?;
                let span = Span::new(token.span.start, operand.span.end);

                Ok(Expression {
                    kind: ExpressionKind::Unary {
                        operator,
                        operand: Box::new(operand),
                    },
                    span,
                })
            }

            TokenKind::LeftBracket => {
                let mut values = Vec::new();
                if !self.check(&TokenKind::RightBracket) {
                    loop {
                        values.push(self.parse_expression(0)?);
                        if !self.match_token(&TokenKind::Comma) {
                            break;
                        }
                    }
                }
                let end = self
                    .consume(
                        &TokenKind::RightBracket,
                        "Expected ']' after array elements",
                    )?
                    .span;
                Ok(Expression {
                    kind: ExpressionKind::Array(values),
                    span: Span::new(token.span.start, end.end),
                })
            }

            TokenKind::LeftParen => {
                let expression = self.parse_expression(0)?;

                let end = self
                    .consume(&TokenKind::RightParen, "Expected ')' after expression")?
                    .span;

                Ok(Expression {
                    span: Span::new(token.span.start, end.end),
                    ..expression
                })
            }

            _ => Err(ParserError {
                message: "Expected expression".into(),
                span: token.span,
            }),
        }
    }

    fn parse_struct_literal(
        &mut self,
        name: String,
        start: Span,
    ) -> Result<Expression, ParserError> {
        self.consume(&TokenKind::LeftBrace, "Expected '{' after struct name")?;

        let mut fields = Vec::new();

        while !self.check(&TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(self.error("Expected '}' after struct fields"));
            }

            let field_name = self.consume_identifier("Expected field name")?;

            self.consume(&TokenKind::Colon, "Expected ':' after field name")?;

            let value = self.parse_expression(0)?;

            fields.push((field_name, value));

            if self.match_token(&TokenKind::Comma) {
                continue;
            }

            if !self.check(&TokenKind::RightBrace) {
                return Err(self.error("Expected ',' or '}' after struct field"));
            }
        }

        let end = self
            .consume(&TokenKind::RightBrace, "Expected '}' after struct fields")?
            .span;

        Ok(Expression {
            kind: ExpressionKind::StructLiteral { name, fields },
            span: Span::new(start.start, end.end),
        })
    }

    fn parse_call(&mut self, callee: Expression) -> Result<Expression, ParserError> {
        let name = match callee.kind {
            ExpressionKind::Identifier(name) => vec![name],
            _ => {
                return Err(ParserError {
                    message: "Invalid function name".into(),
                    span: callee.span,
                });
            }
        };

        self.consume(&TokenKind::LeftParen, "Expected '('")?;

        let mut arguments = Vec::new();

        if !self.check(&TokenKind::RightParen) {
            loop {
                arguments.push(self.parse_expression(0)?);

                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
        }

        let end = self
            .consume(&TokenKind::RightParen, "Expected ')' after arguments")?
            .span;

        Ok(Expression {
            kind: ExpressionKind::Call {
                callee: name,
                arguments,
            },
            span: Span::new(callee.span.start, end.end),
        })
    }

    fn parse_member_expression(
        &mut self,
        expression: Expression,
    ) -> Result<Expression, ParserError> {
        let start = expression.span;
        let mut path = match &expression.kind {
            ExpressionKind::Identifier(name) => Some(vec![name.clone()]),
            _ => None,
        };
        let mut object = expression;

        while self.match_token(&TokenKind::Dot) {
            let name = self.consume_identifier("Expected member name after '.'")?;
            if let Some(path) = &mut path {
                path.push(name.clone());
            } else {
                object = Expression {
                    span: Span::new(object.span.start, self.previous_span().end),
                    kind: ExpressionKind::Member {
                        object: Box::new(object),
                        name: name.clone(),
                    },
                };
            }
        }

        if self.check(&TokenKind::LeftParen) {
            let Some(callee) = path else {
                return Err(ParserError {
                    message: "Only module functions and constructors can be called".into(),
                    span: object.span,
                });
            };
            self.advance();
            let mut arguments = Vec::new();
            if !self.check(&TokenKind::RightParen) {
                loop {
                    arguments.push(self.parse_expression(0)?);
                    if !self.match_token(&TokenKind::Comma) {
                        break;
                    }
                }
            }
            let end = self
                .consume(&TokenKind::RightParen, "Expected ')' after arguments")?
                .span;
            return Ok(Expression {
                kind: ExpressionKind::Call { callee, arguments },
                span: Span::new(start.start, end.end),
            });
        }

        if let Some(path) = path {
            let mut object = Expression {
                kind: ExpressionKind::Identifier(path[0].clone()),
                span: start,
            };
            for name in path.into_iter().skip(1) {
                object = Expression {
                    span: Span::new(object.span.start, self.previous_span().end),
                    kind: ExpressionKind::Member {
                        object: Box::new(object),
                        name,
                    },
                };
            }
            return Ok(object);
        }

        Ok(object)
    }

    fn make_assignment(
        target: Expression,
        value: Expression,
        span: Span,
    ) -> Result<Expression, ParserError> {
        let kind = match target.kind {
            ExpressionKind::Identifier(name) => ExpressionKind::Assignment {
                name,
                value: Box::new(value),
            },
            ExpressionKind::Member { object, name } => ExpressionKind::MemberAssignment {
                object,
                name,
                value: Box::new(value),
            },
            ExpressionKind::Index { object, index } => ExpressionKind::IndexAssignment {
                object,
                index,
                value: Box::new(value),
            },
            _ => {
                return Err(ParserError {
                    message: "Invalid assignment target".into(),
                    span: target.span,
                });
            }
        };
        Ok(Expression { kind, span })
    }

    fn current_compound_operator(&self) -> Option<BinaryOperator> {
        Some(match &self.peek()?.kind {
            TokenKind::PlusEqual => BinaryOperator::Add,
            TokenKind::MinusEqual => BinaryOperator::Subtract,
            TokenKind::StarEqual => BinaryOperator::Multiply,
            TokenKind::SlashEqual => BinaryOperator::Divide,
            TokenKind::PercentEqual => BinaryOperator::Modulo,
            _ => return None,
        })
    }

    fn current_binary_operator(&self) -> Option<(BinaryOperator, u8)> {
        let token = &self.peek()?.kind;

        Some(match token {
            TokenKind::Equal => (BinaryOperator::Assign, 1),
            TokenKind::OrOr => (BinaryOperator::Or, 2),
            TokenKind::Or => (BinaryOperator::BitOr, 3),
            TokenKind::Xor => (BinaryOperator::BitXor, 4),
            TokenKind::And => (BinaryOperator::BitAnd, 5),
            TokenKind::AndAnd => (BinaryOperator::And, 6),
            TokenKind::EqualEqual => (BinaryOperator::Equal, 7),
            TokenKind::BangEqual => (BinaryOperator::NotEqual, 7),
            TokenKind::Less => (BinaryOperator::Less, 8),
            TokenKind::LessEqual => (BinaryOperator::LessEqual, 8),
            TokenKind::Greater => (BinaryOperator::Greater, 8),
            TokenKind::GreaterEqual => (BinaryOperator::GreaterEqual, 8),
            TokenKind::ShiftLeft => (BinaryOperator::ShiftLeft, 9),
            TokenKind::ShiftRight => (BinaryOperator::ShiftRight, 9),
            TokenKind::Plus => (BinaryOperator::Add, 10),
            TokenKind::Minus => (BinaryOperator::Subtract, 10),
            TokenKind::Star => (BinaryOperator::Multiply, 11),
            TokenKind::Slash => (BinaryOperator::Divide, 11),
            TokenKind::Percent => (BinaryOperator::Modulo, 11),
            _ => return None,
        })
    }

    fn consume_identifier(&mut self, message: &str) -> Result<String, ParserError> {
        let token = self.advance().ok_or_else(|| self.error(message))?;

        match token.kind {
            TokenKind::Identifier(name) => Ok(name),
            _ => Err(ParserError {
                message: message.into(),
                span: token.span,
            }),
        }
    }

    fn consume(&mut self, expected: &TokenKind, message: &str) -> Result<Token, ParserError> {
        if self.check(expected) {
            return Ok(self.advance().unwrap());
        }

        Err(self.error(message))
    }

    fn match_token(&mut self, expected: &TokenKind) -> bool {
        if !self.check(expected) {
            return false;
        }

        self.advance();
        true
    }

    fn check(&self, expected: &TokenKind) -> bool {
        self.peek().is_some_and(|token| {
            std::mem::discriminant(&token.kind) == std::mem::discriminant(expected)
        })
    }

    fn advance(&mut self) -> Option<Token> {
        if self.is_at_end() {
            return None;
        }

        let token = self.tokens[self.current].clone();
        self.current += 1;
        Some(token)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn previous_span(&self) -> Span {
        self.tokens[self.current - 1].span
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }

    fn error(&self, message: &str) -> ParserError {
        let span = self.peek().map_or_else(
            || {
                self.tokens
                    .last()
                    .map_or(Span::new(0, 0), |token| Span::empty(token.span.end))
            },
            |token| token.span,
        );

        ParserError {
            message: message.into(),
            span,
        }
    }
}
