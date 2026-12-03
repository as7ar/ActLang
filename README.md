
# GearLang

GearLang is a lightweight interpreted programming language written in Rust, designed for desktop automation.

The project aims to provide a simple and expressive language with familiar syntax, a modular structure, and an extensible runtime.

## Features

- **Interpreted execution** - Execute `.gear` source files directly.
- **Variables and constants** - Mutable and immutable variable declarations.
- **Data types** - Integers, floats, booleans, strings, characters, and null.
- **Functions** - User-defined functions, parameters, and return values.
- **Control flow** - Conditional statements, loops, and switch statements.
- **Data structures** - Arrays and user-defined structs.
- **Operators** - Arithmetic, comparison, logical, assignment, and bitwise operators.
- **Module system** - Local module imports and GitHub repository imports.
- **Extensible runtime** - Register native functions through the Rust runtime API.

## Project Structure

GearLang is organized as a Rust workspace.

| Crate | Description |
|---|---|
| `gearlang` | Command-line interface |
| `gearlang-core` | Shared types and core utilities |
| `gearlang-lexer` | Source code tokenization |
| `gearlang-parser` | Syntax analysis and AST generation |
| `gearlang-runtime` | Interpreter and runtime execution |
| `gearlang-stdlib` | Standard library integration |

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

Run a GearLang source file:

```bash
cargo run -p gearlang -- path/to/file.gear
```

GearLang source files use the `.gear` extension.

## Language Overview

### Variables

GearLang supports mutable variables and constants.

```gearlang
var name = "GearLang";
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

```gearlang
fn add(a: int, b: int): int {
    return a + b;
}
```

### Control Flow

GearLang supports:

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

GearLang supports local module imports and GitHub repository imports.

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

The module cache location can be configured using the `GEARLANG_MODULE_CACHE` environment variable.

If it is not configured, GearLang uses the platform's standard cache directory when available.

## Runtime

GearLang uses a Rust-based interpreter.

The runtime provides:

- Variable environments and scoped execution
- Function registration and invocation
- Expression evaluation
- Struct construction and member access
- Array operations
- Module resolution and execution

Native functions can be registered through the runtime API, allowing Rust functionality to be exposed to GearLang programs.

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
