# ActLang

ActLang is an interpreted programming language written in Rust. It is designed around executing actions through concise scripts, with desktop automation as its initial use case.

## Features

- Interpreted execution of `.act` source files
- Mutable variables and constants
- Integers, floats, booleans, strings, characters, and null
- User-defined functions and structs
- Conditional statements and switch-style matching
- While loops, for-in loops, break, and continue
- Arrays and indexed access
- Arithmetic, comparison, logical, and bitwise operators
- Local and GitHub repository module imports
- Rust-based runtime with native function registration

## Workspace

| Crate | Description |
|---|---|
| `actlang` | Command-line application |
| `actlang-core` | Shared types and diagnostics |
| `actlang-lexer` | Tokenization |
| `actlang-parser` | Parsing and AST |
| `actlang-runtime` | Interpreter and runtime |
| `actlang-stdlib` | Standard library integration |

## Requirements

- Rust stable
- Cargo

## Build

```sh
git clone https://github.com/as7ar/GearLang.git
cd GearLang
cargo build --workspace --release
```

## Run

```sh
cargo run -p actlang -- path/to/script.act
```

ActLang source files use the `.act` extension.

## Modules

ActLang supports relative local imports and GitHub repository imports. GitHub repositories are cloned on first use and reused from the local module cache.

Set `ACTLANG_MODULE_CACHE` to customize the module cache directory.

## Development

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

## License

ActLang is currently under development.
