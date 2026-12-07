mod environment;
mod interpreter;
mod value;

pub use environment::*;
pub use interpreter::*;
pub use value::*;

#[cfg(test)]
mod tests {
    use actlang_core::Span;
    use actlang_parser::{
        BinaryOperator, Expression, ExpressionKind, FunctionParameter, Literal, Program, Statement,
        StatementKind, TypeName,
    };

    use crate::{Environment, EnvironmentError, Interpreter, Value};

    fn span() -> Span {
        Span::new(0, 0)
    }

    fn literal(value: Literal) -> Expression {
        Expression {
            kind: ExpressionKind::Literal(value),
            span: span(),
        }
    }

    fn integer(value: i64) -> Expression {
        literal(Literal::Integer(value))
    }

    fn identifier(name: &str) -> Expression {
        Expression {
            kind: ExpressionKind::Identifier(name.into()),
            span: span(),
        }
    }

    fn binary(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        Expression {
            kind: ExpressionKind::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            },
            span: span(),
        }
    }

    fn declaration(name: &str, initializer: Option<Expression>, is_const: bool) -> Statement {
        Statement {
            kind: StatementKind::VariableDeclaration {
                name: name.into(),
                ty: None,
                initializer,
                is_const,
            },
            span: span(),
        }
    }

    fn expression_statement(expression: Expression) -> Statement {
        Statement {
            kind: StatementKind::Expression(expression),
            span: span(),
        }
    }

    fn program(statements: Vec<Statement>) -> Program {
        Program { statements }
    }

    #[test]
    fn environment_define_and_get() {
        let mut environment = Environment::new();

        environment.define("x", Value::Integer(10), false).unwrap();

        assert_eq!(environment.get("x"), Ok(Value::Integer(10)));
    }

    #[test]
    fn environment_assign() {
        let mut environment = Environment::new();

        environment.define("x", Value::Integer(10), false).unwrap();

        environment.assign("x", Value::Integer(20)).unwrap();

        assert_eq!(environment.get("x"), Ok(Value::Integer(20)));
    }

    #[test]
    fn environment_rejects_constant_assignment() {
        let mut environment = Environment::new();

        environment.define("x", Value::Integer(10), true).unwrap();

        assert_eq!(
            environment.assign("x", Value::Integer(20)),
            Err(EnvironmentError::ConstantAssignment("x".into()))
        );
    }

    #[test]
    fn environment_rejects_duplicate_declaration() {
        let mut environment = Environment::new();

        environment.define("x", Value::Integer(10), false).unwrap();

        assert_eq!(
            environment.define("x", Value::Integer(20), false),
            Err(EnvironmentError::AlreadyDeclared("x".into()))
        );
    }

    #[test]
    fn environment_rejects_assignment_with_wrong_declared_type() {
        let mut environment = Environment::new();
        environment
            .define_typed("count", Value::Integer(1), false, Some(TypeName::Int))
            .unwrap();
        assert_eq!(
            environment.assign("count", Value::String("wrong".into())),
            Err(EnvironmentError::TypeMismatch("count".into()))
        );
    }

    #[test]
    fn environment_rejects_undefined_variable() {
        let environment = Environment::new();

        assert_eq!(
            environment.get("x"),
            Err(EnvironmentError::UndefinedVariable("x".into()))
        );
    }

    #[test]
    fn interpreter_evaluates_arithmetic() {
        let mut interpreter = Interpreter::new();

        let expression = binary(integer(10), BinaryOperator::Add, integer(20));

        assert_eq!(interpreter.evaluate(&expression), Ok(Value::Integer(30)));
    }

    #[test]
    fn interpreter_evaluates_mixed_numeric_operations() {
        let mut interpreter = Interpreter::new();

        let expression = binary(
            integer(10),
            BinaryOperator::Add,
            literal(Literal::Float(2.5)),
        );

        assert_eq!(interpreter.evaluate(&expression), Ok(Value::Float(12.5)));
    }

    #[test]
    fn interpreter_declares_variables() {
        let mut interpreter = Interpreter::new();

        let program = program(vec![declaration("x", Some(integer(10)), false)]);

        interpreter.interpret(&program).unwrap();

        assert_eq!(
            interpreter.environment().borrow().get("x"),
            Ok(Value::Integer(10))
        );
    }

    #[test]
    fn interpreter_assigns_variables() {
        let mut interpreter = Interpreter::new();

        let assignment = Expression {
            kind: ExpressionKind::Assignment {
                name: "x".into(),
                value: Box::new(integer(20)),
            },
            span: span(),
        };

        let program = program(vec![
            declaration("x", Some(integer(10)), false),
            expression_statement(assignment),
        ]);

        interpreter.interpret(&program).unwrap();

        assert_eq!(
            interpreter.environment().borrow().get("x"),
            Ok(Value::Integer(20))
        );
    }

    #[test]
    fn interpreter_rejects_constant_assignment() {
        let mut interpreter = Interpreter::new();

        let assignment = Expression {
            kind: ExpressionKind::Assignment {
                name: "x".into(),
                value: Box::new(integer(20)),
            },
            span: span(),
        };

        let program = program(vec![
            declaration("x", Some(integer(10)), true),
            expression_statement(assignment),
        ]);

        assert!(interpreter.interpret(&program).is_err());
    }

    #[test]
    fn interpreter_evaluates_if_statement() {
        let mut interpreter = Interpreter::new();

        let then_branch = Box::new(Statement {
            kind: StatementKind::Block(vec![declaration("result", Some(integer(100)), false)]),
            span: span(),
        });

        let statement = Statement {
            kind: StatementKind::If {
                condition: literal(Literal::Boolean(true)),
                then_branch,
                else_branch: None,
            },
            span: span(),
        };

        interpreter.interpret(&program(vec![statement])).unwrap();

        assert_eq!(
            interpreter.environment().borrow().get("result"),
            Err(EnvironmentError::UndefinedVariable("result".into()))
        );
    }

    #[test]
    fn interpreter_creates_block_scope() {
        let mut interpreter = Interpreter::new();

        let block = Statement {
            kind: StatementKind::Block(vec![declaration("local", Some(integer(10)), false)]),
            span: span(),
        };

        interpreter.interpret(&program(vec![block])).unwrap();

        assert_eq!(
            interpreter.environment().borrow().get("local"),
            Err(EnvironmentError::UndefinedVariable("local".into()))
        );
    }

    #[test]
    fn interpreter_registers_native_function() {
        let mut interpreter = Interpreter::new();

        interpreter.register_function(vec!["test".into(), "add".into()], |arguments| {
            let (Some(Value::Integer(a)), Some(Value::Integer(b))) =
                (arguments.first(), arguments.get(1))
            else {
                return Err(crate::RuntimeError::new(
                    "Expected two integer arguments",
                    span(),
                ));
            };

            Ok(Value::Integer(a + b))
        });

        let expression = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["test".into(), "add".into()],
                arguments: vec![integer(10), integer(20)],
            },
            span: span(),
        };

        assert_eq!(interpreter.evaluate(&expression), Ok(Value::Integer(30)));
    }

    #[test]
    fn interpreter_rejects_unknown_function() {
        let mut interpreter = Interpreter::new();

        let expression = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["unknown".into()],
                arguments: vec![],
            },
            span: span(),
        };

        assert!(interpreter.evaluate(&expression).is_err());
    }

    #[test]
    fn interpreter_short_circuits_and() {
        let mut interpreter = Interpreter::new();

        let expression = binary(
            literal(Literal::Boolean(false)),
            BinaryOperator::And,
            identifier("undefined"),
        );

        assert_eq!(interpreter.evaluate(&expression), Ok(Value::Boolean(false)));
    }

    #[test]
    fn interpreter_short_circuits_or() {
        let mut interpreter = Interpreter::new();

        let expression = binary(
            literal(Literal::Boolean(true)),
            BinaryOperator::Or,
            identifier("undefined"),
        );

        assert_eq!(interpreter.evaluate(&expression), Ok(Value::Boolean(true)));
    }

    #[test]
    fn interpreter_evaluates_logical_operators_without_panicking() {
        let mut interpreter = Interpreter::new();
        assert_eq!(
            interpreter.evaluate(&binary(
                literal(Literal::Boolean(true)),
                BinaryOperator::And,
                literal(Literal::Boolean(true))
            )),
            Ok(Value::Boolean(true))
        );
        assert_eq!(
            interpreter.evaluate(&binary(
                literal(Literal::Boolean(false)),
                BinaryOperator::Or,
                literal(Literal::Boolean(true))
            )),
            Ok(Value::Boolean(true))
        );
    }

    #[test]
    fn interpreter_evaluates_null_and_bitwise_operators() {
        let mut interpreter = Interpreter::new();
        assert_eq!(
            interpreter.evaluate(&literal(Literal::Null)),
            Ok(Value::Null)
        );
        assert_eq!(
            interpreter.evaluate(&binary(integer(6), BinaryOperator::BitAnd, integer(3))),
            Ok(Value::Integer(2))
        );
        assert_eq!(
            interpreter.evaluate(&binary(integer(1), BinaryOperator::ShiftLeft, integer(3))),
            Ok(Value::Integer(8))
        );
    }

    #[test]
    fn interpreter_executes_while_loop_and_break() {
        let mut interpreter = Interpreter::new();
        let condition = binary(identifier("x"), BinaryOperator::Less, integer(5));
        let increment = Expression {
            kind: ExpressionKind::Assignment {
                name: "x".into(),
                value: Box::new(binary(identifier("x"), BinaryOperator::Add, integer(1))),
            },
            span: span(),
        };
        let body = Statement {
            kind: StatementKind::Block(vec![
                expression_statement(increment),
                Statement {
                    kind: StatementKind::If {
                        condition: binary(identifier("x"), BinaryOperator::Equal, integer(3)),
                        then_branch: Box::new(Statement {
                            kind: StatementKind::Break,
                            span: span(),
                        }),
                        else_branch: None,
                    },
                    span: span(),
                },
            ]),
            span: span(),
        };
        interpreter
            .interpret(&program(vec![
                declaration("x", Some(integer(0)), false),
                Statement {
                    kind: StatementKind::While {
                        condition,
                        body: Box::new(body),
                    },
                    span: span(),
                },
            ]))
            .unwrap();
        assert_eq!(
            interpreter.environment().borrow().get("x"),
            Ok(Value::Integer(3))
        );
    }

    #[test]
    fn interpreter_calls_user_defined_function() {
        let mut interpreter = Interpreter::new();
        let function = Statement {
            kind: StatementKind::Function {
                name: "add".into(),
                parameters: vec![
                    FunctionParameter {
                        name: "a".into(),
                        ty: Some(TypeName::Int),
                    },
                    FunctionParameter {
                        name: "b".into(),
                        ty: Some(TypeName::Int),
                    },
                ],
                return_type: Some(TypeName::Int),
                body: Box::new(Statement {
                    kind: StatementKind::Block(vec![Statement {
                        kind: StatementKind::Return(Some(binary(
                            identifier("a"),
                            BinaryOperator::Add,
                            identifier("b"),
                        ))),
                        span: span(),
                    }]),
                    span: span(),
                }),
            },
            span: span(),
        };
        interpreter.interpret(&program(vec![function])).unwrap();
        let call = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["add".into()],
                arguments: vec![integer(20), integer(22)],
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&call), Ok(Value::Integer(42)));
    }

    #[test]
    fn interpreter_evaluates_array_indexing() {
        let mut interpreter = Interpreter::new();
        let array = Expression {
            kind: ExpressionKind::Array(vec![integer(10), integer(20)]),
            span: span(),
        };
        let index = Expression {
            kind: ExpressionKind::Index {
                object: Box::new(array),
                index: Box::new(integer(1)),
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&index), Ok(Value::Integer(20)));
    }

    #[test]
    fn interpreter_constructs_struct_and_reads_field() {
        let mut interpreter = Interpreter::new();
        let declaration = Statement {
            kind: StatementKind::Struct {
                name: "Point".into(),
                fields: vec![
                    actlang_parser::StructField {
                        name: "x".into(),
                        ty: TypeName::Int,
                    },
                    actlang_parser::StructField {
                        name: "y".into(),
                        ty: TypeName::Int,
                    },
                ],
            },
            span: span(),
        };
        interpreter.interpret(&program(vec![declaration])).unwrap();
        let point = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["Point".into()],
                arguments: vec![integer(3), integer(4)],
            },
            span: span(),
        };
        let member = Expression {
            kind: ExpressionKind::Member {
                object: Box::new(point),
                name: "y".into(),
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&member), Ok(Value::Integer(4)));
    }

    #[test]
    fn interpreter_assigns_struct_fields_and_checks_custom_types() {
        let mut interpreter = Interpreter::new();
        let point = Statement {
            kind: StatementKind::Struct {
                name: "Point".into(),
                fields: vec![actlang_parser::StructField {
                    name: "x".into(),
                    ty: TypeName::Int,
                }],
            },
            span: span(),
        };
        let constructor = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["Point".into()],
                arguments: vec![integer(1)],
            },
            span: span(),
        };
        let variable = Statement {
            kind: StatementKind::VariableDeclaration {
                name: "point".into(),
                ty: Some(TypeName::Custom("Point".into())),
                initializer: Some(constructor),
                is_const: false,
            },
            span: span(),
        };
        let assignment = Expression {
            kind: ExpressionKind::MemberAssignment {
                object: Box::new(identifier("point")),
                name: "x".into(),
                value: Box::new(integer(9)),
            },
            span: span(),
        };
        interpreter
            .interpret(&program(vec![
                point,
                variable,
                expression_statement(assignment),
            ]))
            .unwrap();
        let member = Expression {
            kind: ExpressionKind::Member {
                object: Box::new(identifier("point")),
                name: "x".into(),
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&member), Ok(Value::Integer(9)));
    }

    #[test]
    fn interpreter_iterates_over_arrays() {
        let mut interpreter = Interpreter::new();
        let iterable = Expression {
            kind: ExpressionKind::Array(vec![integer(1), integer(2), integer(3)]),
            span: span(),
        };
        let increment = Expression {
            kind: ExpressionKind::Assignment {
                name: "sum".into(),
                value: Box::new(binary(
                    identifier("sum"),
                    BinaryOperator::Add,
                    identifier("item"),
                )),
            },
            span: span(),
        };
        let loop_statement = Statement {
            kind: StatementKind::For {
                name: "item".into(),
                iterable,
                body: Box::new(Statement {
                    kind: StatementKind::Block(vec![expression_statement(increment)]),
                    span: span(),
                }),
            },
            span: span(),
        };
        interpreter
            .interpret(&program(vec![
                declaration("sum", Some(integer(0)), false),
                loop_statement,
            ]))
            .unwrap();
        assert_eq!(
            interpreter.environment().borrow().get("sum"),
            Ok(Value::Integer(6))
        );
    }

    #[test]
    fn interpreter_mutates_nested_array_and_struct_values() {
        let mut interpreter = Interpreter::new();
        let point = Statement {
            kind: StatementKind::Struct {
                name: "Point".into(),
                fields: vec![actlang_parser::StructField {
                    name: "x".into(),
                    ty: TypeName::Int,
                }],
            },
            span: span(),
        };
        let point_value = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["Point".into()],
                arguments: vec![integer(1)],
            },
            span: span(),
        };
        let array = Expression {
            kind: ExpressionKind::Array(vec![point_value]),
            span: span(),
        };
        let values = declaration("values", Some(array), false);
        let indexed = Expression {
            kind: ExpressionKind::Index {
                object: Box::new(identifier("values")),
                index: Box::new(integer(0)),
            },
            span: span(),
        };
        let assignment = Expression {
            kind: ExpressionKind::MemberAssignment {
                object: Box::new(indexed),
                name: "x".into(),
                value: Box::new(integer(42)),
            },
            span: span(),
        };
        interpreter
            .interpret(&program(vec![
                point,
                values,
                expression_statement(assignment),
            ]))
            .unwrap();
        let indexed = Expression {
            kind: ExpressionKind::Index {
                object: Box::new(identifier("values")),
                index: Box::new(integer(0)),
            },
            span: span(),
        };
        let member = Expression {
            kind: ExpressionKind::Member {
                object: Box::new(indexed),
                name: "x".into(),
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&member), Ok(Value::Integer(42)));
    }

    #[test]
    fn interpreter_assigns_array_elements() {
        let mut interpreter = Interpreter::new();
        let array = Expression {
            kind: ExpressionKind::Array(vec![integer(1), integer(2)]),
            span: span(),
        };
        let target = Expression {
            kind: ExpressionKind::IndexAssignment {
                object: Box::new(identifier("values")),
                index: Box::new(integer(1)),
                value: Box::new(integer(9)),
            },
            span: span(),
        };
        interpreter
            .interpret(&program(vec![
                declaration("values", Some(array), false),
                expression_statement(target),
            ]))
            .unwrap();
        let index = Expression {
            kind: ExpressionKind::Index {
                object: Box::new(identifier("values")),
                index: Box::new(integer(1)),
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&index), Ok(Value::Integer(9)));
    }

    #[test]
    fn interpreter_rejects_wrong_type_after_declaration() {
        let mut interpreter = Interpreter::new();
        let declaration = Statement {
            kind: StatementKind::VariableDeclaration {
                name: "count".into(),
                ty: Some(TypeName::Int),
                initializer: Some(integer(1)),
                is_const: false,
            },
            span: span(),
        };
        let assignment = Expression {
            kind: ExpressionKind::Assignment {
                name: "count".into(),
                value: Box::new(literal(Literal::String("wrong".into()))),
            },
            span: span(),
        };
        assert!(
            interpreter
                .interpret(&program(vec![
                    declaration,
                    expression_statement(assignment)
                ]))
                .is_err()
        );
    }

    #[test]
    fn interpreter_resolves_aliased_module_imports() {
        let mut interpreter = Interpreter::new();
        interpreter.register_function(vec!["stdlib".into(), "identity".into()], |arguments| {
            arguments
                .first()
                .cloned()
                .ok_or_else(|| crate::RuntimeError::new("Expected one argument", span()))
        });
        let import = Statement {
            kind: StatementKind::Import {
                path: vec!["stdlib".into()],
                alias: Some("io".into()),
            },
            span: span(),
        };
        interpreter.interpret(&program(vec![import])).unwrap();
        let call = Expression {
            kind: ExpressionKind::Call {
                callee: vec!["io".into(), "identity".into()],
                arguments: vec![integer(42)],
            },
            span: span(),
        };
        assert_eq!(interpreter.evaluate(&call), Ok(Value::Integer(42)));
    }

    #[test]
    fn interpreter_rejects_control_flow_outside_valid_contexts() {
        let mut interpreter = Interpreter::new();
        assert!(
            interpreter
                .interpret(&program(vec![Statement {
                    kind: StatementKind::Break,
                    span: span(),
                }]))
                .is_err()
        );

        let mut interpreter = Interpreter::new();
        assert!(
            interpreter
                .interpret(&program(vec![Statement {
                    kind: StatementKind::Continue,
                    span: span(),
                }]))
                .is_err()
        );

        let mut interpreter = Interpreter::new();
        assert!(
            interpreter
                .interpret(&program(vec![Statement {
                    kind: StatementKind::Return(None),
                    span: span(),
                }]))
                .is_err()
        );
    }

    #[test]
    fn interpreter_rejects_division_by_zero() {
        let mut interpreter = Interpreter::new();

        let expression = binary(integer(10), BinaryOperator::Divide, integer(0));

        assert!(interpreter.evaluate(&expression).is_err());
    }
    #[test]
    fn interpreter_imports_relative_source_modules() {
        use std::fs;

        let root = std::env::temp_dir().join(format!("actlang-module-test-{}", std::process::id()));
        let modules = root.join("modules");
        fs::create_dir_all(&modules).unwrap();
        fs::write(
            modules.join("core.act"),
            "fn helper(): int { return 42; } fn value(): int { return helper(); }",
        )
        .unwrap();
        let entry = root.join("main.act");
        fs::write(
            &entry,
            "import ./modules/core; var result: int = core.value();",
        )
        .unwrap();

        let mut interpreter = Interpreter::new();
        interpreter.interpret_file(&entry).unwrap();
        assert_eq!(
            interpreter.environment().borrow().get("result"),
            Ok(Value::Integer(42))
        );

        fs::remove_dir_all(root).unwrap();
    }
}
