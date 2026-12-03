
# ActLang

ActLang is a lightweight interpreted programming language written in Rust, designed for desktop automation.

The project aims to provide a simple and expressive language with familiar syntax, a modular structure, and an extensible runtime.

## Features

- **Interpreted execution** - Execute `.act` source files directly.
- **Variables and constants** - Mutable and immutable variable declarations.
- **Data types** - Integers, floats, booleans, strings, characters, and null.
- **Functions** - User-defined functions, parameters, and return values.
- **Control flow** - Conditional statements, loops, and switch statements.
- **Data structures** - Arrays and user-defined structs.
- **Operators** - Arithmetic, comparison, logical, assignment, and bitwise operators.
- **Module system** - Local module imports and GitHub repository imports.
- **Extensible runtime** - Register native functions through the Rust runtime API.

## Project Structure

ActLang is organized as a Rust workspace.

| Crate | Description |
|---|---|
| `actlang` | Command-line interface |
| `actlang-core` | Shared types and core utilities |
| `actlang-lexer` | Source code tokenization |
| `actlang-parser` | Syntax analysis and AST generation |
| `actlang-runtime` | Interpreter and runtime execution |
| `actlang-stdlib` | Standard library integration |

## Requirements

- Rust
- Cargo

## Installation

Clone the repository:

```bash
git clone https://github.com/as7ar/GearLang.git
cd GearLang
```

Build the workspace:

```bash
cargo build --workspace
```

## Usage

Run an ActLang source file:

```bash
cargo run -p actlang -- path/to/file.act
```

ActLang source files use the `.act` extension.

## Language Overview

### Variables

ActLang supports mutable variables and constants.

```actlang
var name = "ActLang";
var version: int = 1;

const var enabled = true;
```

### Data Types

The language supports the following built-in types:

- `int`
- `float`
- `bool`
- `string`
- `char`

It also supports custom types defined through structs.

### Functions

Functions can be declared using `fn` or `function`.

```actlang
fn add(a: int, b: int): int {
    return a + b;
}
```

### Control Flow

ActLang supports:

- `if` / `else`
- `while`
- `for ... in`
- `break`
- `continue`
- `switch`

### Arrays and Structs

Arrays support indexing and assignment.

Structs provide user-defined data structures with named fields and member access.

### Modules

ActLang supports local module imports and GitHub repository imports.

GitHub repositories can be registered with `define` and imported through their assigned aliases.

Local modules can be imported using relative paths.

## Module System

The module system supports:

- Local relative imports
- GitHub repository imports
- Import aliases
- Module namespaces
- Module caching
- Circular import detection

GitHub repositories are cloned on first use and reused from the local module cache.

The module cache location can be configured using the `ACTLANG_MODULE_CACHE` environment variable.

If it is not configured, ActLang uses the platform's standard cache directory when available.

## Runtime

ActLang uses a Rust-based interpreter.

The runtime provides:

- Variable environments and scoped execution
- Function registration and invocation
- Expression evaluation
- Struct construction and member access
- Array operations
- Module resolution and execution

Native functions can be registered through the runtime API, allowing Rust functionality to be exposed to ActLang programs.

## Development

Run all workspace tests:

```bash
cargo test --workspace
```

Check formatting:

```bash
cargo fmt --all -- --check
```

Build all crates:

```bash
cargo build --workspace
```

## Roadmap

- [ ] Expand standard library
- [ ] Desktop automation APIs
- [ ] Windows support
- [ ] Runtime performance improvements
- [ ] Additional language features

## License

This project is currently under development.
