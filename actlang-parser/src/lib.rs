mod ast;
mod parser;

pub use ast::*;
pub use parser::*;

#[cfg(test)]
mod tests {
    use super::*;
    use actlang_lexer::Lexer;

    fn parse(source: &str) -> Result<Program, ParserError> {
        let tokens = Lexer::tokenize(source)
            .into_iter()
            .map(|token| {
                token.map_err(|span| ParserError {
                    message: "Lexer error".into(),
                    span,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Parser::parse(&tokens)
    }

    #[test]
    fn parse_github_define_and_slash_import_without_semicolons() {
        let program = parse("define https://github.com/usr/mylib mlib\nimport mlib/core").unwrap();
        assert!(matches!(&program.statements[0].kind,
            StatementKind::Define { url, alias } if url == "https://github.com/usr/mylib" && alias == "mlib"
        ));
        assert!(matches!(&program.statements[1].kind,
            StatementKind::Import { path, alias: None } if path == &vec!["mlib".to_string(), "core".to_string()]
        ));
    }

    #[test]
    fn parse_relative_module_import() {
        let program = parse("import ./modules/core;").unwrap();
        assert!(matches!(&program.statements[0].kind,
            StatementKind::Import { path, .. } if path == &vec![".".to_string(), "modules".to_string(), "core".to_string()]
        ));
    }

    #[test]
    fn parse_variable_declaration() {
        let program = parse("var x: int = 10;").unwrap();

        assert_eq!(program.statements.len(), 1);

        assert!(matches!(
            &program.statements[0].kind,
            StatementKind::VariableDeclaration {
                name,
                ty: Some(TypeName::Int),
                initializer: Some(_),
                is_const: false,
            } if name == "x"
        ));
    }

    #[test]
    fn parse_const_declaration() {
        let program = parse("const var x: int = 10;").unwrap();

        assert!(matches!(
            &program.statements[0].kind,
            StatementKind::VariableDeclaration { is_const: true, .. }
        ));
    }

    #[test]
    fn parse_binary_expression() {
        let program = parse("var x = 10 + 20;").unwrap();

        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };

        assert!(matches!(
            expression.kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::Add,
                ..
            }
        ));
    }

    #[test]
    fn parse_operator_precedence() {
        let program = parse("var x = 10 + 20 * 30;").unwrap();

        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };

        let ExpressionKind::Binary {
            operator: BinaryOperator::Add,
            right,
            ..
        } = &expression.kind
        else {
            panic!("Expected addition as root expression");
        };

        assert!(matches!(
            right.kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::Multiply,
                ..
            }
        ));
    }

    #[test]
    fn parse_function_call() {
        let program = parse("stdlib.println(\"hello\");").unwrap();

        let StatementKind::Expression(expression) = &program.statements[0].kind else {
            panic!("Expected expression statement");
        };

        assert!(matches!(
            &expression.kind,
            ExpressionKind::Call { callee, arguments }
                if callee == &["stdlib", "println"] && arguments.len() == 1
        ));
    }

    #[test]
    fn parse_if_else() {
        let program = parse(
            "if (x + y) > 20 {
                stdlib.println(\"bigger\");
            } else {
                stdlib.println(\"smaller\");
            }",
        )
        .unwrap();

        assert!(matches!(
            program.statements[0].kind,
            StatementKind::If {
                else_branch: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn parse_nested_blocks() {
        let program = parse(
            "if true {
                if false {
                    var x = 10;
                }
            }",
        )
        .unwrap();

        assert_eq!(program.statements.len(), 1);
    }

    #[test]
    fn parse_assignment() {
        let program = parse("var x = 10; x = 20;").unwrap();

        let StatementKind::Expression(expression) = &program.statements[1].kind else {
            panic!("Expected expression statement");
        };

        assert!(matches!(expression.kind, ExpressionKind::Assignment { .. }));
    }

    #[test]
    fn parse_unary_expression() {
        let program = parse("var x = -10;").unwrap();

        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };

        assert!(matches!(
            expression.kind,
            ExpressionKind::Unary {
                operator: UnaryOperator::Negate,
                ..
            }
        ));
    }

    #[test]
    fn parse_equality_without_assignment() {
        let program = parse("var result = 10 == 10;").unwrap();
        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };
        assert!(matches!(
            expression.kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::Equal,
                ..
            }
        ));
    }

    #[test]
    fn parse_null_literal() {
        let program = parse("var value = null;").unwrap();
        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };
        assert!(matches!(
            expression.kind,
            ExpressionKind::Literal(Literal::Null)
        ));
    }

    #[test]
    fn parse_bitwise_precedence() {
        let program = parse("var value = 1 | 2 & 3;").unwrap();
        let StatementKind::VariableDeclaration {
            initializer: Some(expression),
            ..
        } = &program.statements[0].kind
        else {
            panic!("Expected variable declaration");
        };
        let ExpressionKind::Binary {
            operator: BinaryOperator::BitOr,
            right,
            ..
        } = &expression.kind
        else {
            panic!("Expected bitwise OR at the root");
        };
        assert!(matches!(
            right.kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::BitAnd,
                ..
            }
        ));
    }

    #[test]
    fn parse_compound_assignment() {
        let program = parse("var value = 1; value += 2;").unwrap();
        let StatementKind::Expression(expression) = &program.statements[1].kind else {
            panic!("Expected assignment expression");
        };
        assert!(matches!(expression.kind, ExpressionKind::Assignment { .. }));
    }

    #[test]
    fn parse_increment_expression() {
        let program = parse("var value = 1; value++; ++value;").unwrap();
        assert!(matches!(
            program.statements[1].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::Assignment { .. },
                ..
            })
        ));
        assert!(matches!(
            program.statements[2].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::Assignment { .. },
                ..
            })
        ));
    }

    #[test]
    fn parse_while_and_for_in_loops() {
        let program =
            parse("while true { break; } for character in \"gear\" { continue; }").unwrap();
        assert!(matches!(
            program.statements[0].kind,
            StatementKind::While { .. }
        ));
        assert!(matches!(
            program.statements[1].kind,
            StatementKind::For { .. }
        ));
    }

    #[test]
    fn parse_function_and_return() {
        let program = parse("function add(a: int, b: int): int { return a + b; }").unwrap();
        assert!(matches!(
            program.statements[0].kind,
            StatementKind::Function { .. }
        ));
    }

    #[test]
    fn parse_struct_arrays_and_member_access() {
        let program = parse("struct Player { name: string; score: int; } var players = [1, 2, 3]; var score = players[1]; var name = player.name;").unwrap();
        assert!(matches!(
            program.statements[0].kind,
            StatementKind::Struct { .. }
        ));
        let StatementKind::VariableDeclaration {
            initializer: Some(array),
            ..
        } = &program.statements[1].kind
        else {
            panic!("Expected array initializer");
        };
        assert!(matches!(array.kind, ExpressionKind::Array(_)));
        let StatementKind::VariableDeclaration {
            initializer: Some(index),
            ..
        } = &program.statements[2].kind
        else {
            panic!("Expected index initializer");
        };
        assert!(matches!(index.kind, ExpressionKind::Index { .. }));
        let StatementKind::VariableDeclaration {
            initializer: Some(member),
            ..
        } = &program.statements[3].kind
        else {
            panic!("Expected member initializer");
        };
        assert!(matches!(member.kind, ExpressionKind::Member { .. }));
    }

    #[test]
    fn parse_struct_field_assignment() {
        let program = parse("player.name = \"gear\";").unwrap();
        let StatementKind::Expression(expression) = &program.statements[0].kind else {
            panic!("Expected field assignment");
        };
        assert!(matches!(
            expression.kind,
            ExpressionKind::MemberAssignment { .. }
        ));
    }

    #[test]
    fn parse_index_assignment() {
        let program = parse("values[0] = 42;").unwrap();
        let StatementKind::Expression(expression) = &program.statements[0].kind else {
            panic!("Expected indexed assignment");
        };
        assert!(matches!(
            expression.kind,
            ExpressionKind::IndexAssignment { .. }
        ));
    }

    #[test]
    fn parse_compound_and_increment_assignments_on_members_and_indexes() {
        let program =
            parse("player.score += 1; values[0] *= 2; ++player.score; values[1]--;").unwrap();
        assert!(matches!(
            program.statements[0].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::MemberAssignment { .. },
                ..
            })
        ));
        assert!(matches!(
            program.statements[1].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::IndexAssignment { .. },
                ..
            })
        ));
        assert!(matches!(
            program.statements[2].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::MemberAssignment { .. },
                ..
            })
        ));
        assert!(matches!(
            program.statements[3].kind,
            StatementKind::Expression(Expression {
                kind: ExpressionKind::IndexAssignment { .. },
                ..
            })
        ));
    }

    #[test]
    fn parse_import_with_alias() {
        let program = parse("import stdlib.io as io;").unwrap();
        assert!(matches!(
            &program.statements[0].kind,
            StatementKind::Import { path, alias: Some(alias) }
                if path == &["stdlib", "io"] && alias == "io"
        ));
    }

    #[test]
    fn parse_invalid_declaration() {
        assert!(parse("var = 10;").is_err());
    }

    #[test]
    fn parse_missing_semicolon() {
        assert!(parse("var x = 10").is_err());
    }

    #[test]
    fn parse_missing_block_closing_brace() {
        assert!(parse("if true { var x = 10;").is_err());
    }
}
