use std::{env, fs, process::ExitCode};

use gearlang_lexer::Lexer;
use gearlang_parser::Parser;
use gearlang_runtime::Interpreter;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let path = env::args()
        .nth(1)
        .ok_or_else(|| "Usage: gearlang <file.gear>".to_string())?;

    if !path.ends_with(".gear") {
        return Err("Expected a .gear file".into());
    }

    let source =
        fs::read_to_string(&path).map_err(|error| format!("Failed to read '{path}': {error}"))?;

    let tokens = Lexer::tokenize(&source);

    let mut valid_tokens = Vec::with_capacity(tokens.len());

    for token in tokens {
        match token {
            Ok(token) => valid_tokens.push(token),
            Err(span) => {
                return Err(format!(
                    "{path}:{}: lexical error",
                    location(&source, span.start)
                ));
            }
        }
    }

    let parser = Parser::new(&valid_tokens);

    let _program = parser.parse_program().map_err(|error| {
        format!(
            "{path}:{}: {}",
            location(&source, error.span.start),
            error.message
        )
    })?;

    let mut interpreter = Interpreter::new();

    gearlang_stdlib::register(&mut interpreter);

    interpreter.interpret_file(&path).map_err(|error| {
        format!(
            "{path}:{}: runtime error: {}",
            location(&source, error.span.start),
            error.message
        )
    })?;

    Ok(())
}

fn location(source: &str, offset: usize) -> String {
    let offset = offset.min(source.len());
    let prefix = &source[..offset];

    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;

    let column = prefix
        .rsplit('\n')
        .next()
        .map_or(1, |line| line.chars().count() + 1);

    format!("{line}:{column}")
}
