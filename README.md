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
git clone https://github.com/as7ar/ActLang.git
cd ActLang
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

## Desktop Automation

The standard library exposes desktop automation modules directly:

| Module | Functions |
|---|---|
| `keyboard` | `type_text(text)`, `press(key)`, `release(key)`, `click(key)` |
| `mouse` | `move_to(x, y)`, `move_by(x, y)`, `click(button)`, `press(button)`, `release(button)`, `drag_to(x, y)`, `drag(start_x, start_y, end_x, end_y)`, `scroll(amount)`, `scroll_horizontal(amount)` |
| `screen` | `count()`, `displays()`, `primary()`, `width()`, `height()` |
| `os` | `open(application)`, `focus(value)`, `focus_title(title)`, `focus_process(pid)` |
| `timer` | `sleep(ms)`, `now()`, `elapsed(start)` |
| `time` | `unix()`, `unix_ms()` |
| `math` | `abs`, `sqrt`, `floor`, `ceil`, `round`, `sin`, `cos`, `tan`, `ln`, `log10`, `min`, `max`, `pow`, `atan2`, `clamp`, `pi`, `e` |
| `string` | `len`, `contains`, `starts_with`, `ends_with`, `trim`, `lower`, `upper`, `replace`, `split`, `join`, `repeat` |
| `fs` | `read`, `write`, `append`, `exists`, `is_file`, `is_dir`, `create_dir`, `remove`, `copy`, `rename`, `list` |
| `path` | `join`, `parent`, `file_name`, `extension`, `exists`, `is_absolute`, `is_relative` |
| `env` | `get`, `set`, `remove`, `current_dir`, `set_current_dir` |
| `process` | `id`, `run` |
| `random` | `int(min, max)`, `float()`, `bool()` |
| `io` | `read_line()`, `write(...)`, `eprintln(...)` |
| `json` | `parse(source)`, `stringify(value)`, `pretty(value)` |
| `array` | `len`, `is_empty`, `contains`, `first`, `last`, `get` |

`mouse.drag_to(x, y)` holds the left button and drags from the current pointer position. `mouse.drag(start_x, start_y, end_x, end_y)` moves to the starting coordinate, holds the left button, and drags to the ending coordinate.

Keyboard keys accept names such as `ctrl`, `shift`, `alt`, `enter`, `escape`, arrow keys, `f1` through `f12`, or a single character. Mouse buttons accept `left`, `right`, `middle`, `back`, and `forward`.

`screen.displays()` returns an array of `Display` values. Each value provides `id`, `name`, `x`, `y`, `width`, `height`, `scale_factor`, `refresh_rate`, and `is_primary` fields. `screen.width()` and `screen.height()` refer to the primary display.

`os.open(application)` launches an application by its desktop application ID or executable name. On GNOME, `os.open("texteditor")` is an alias for GNOME Text Editor. `os.focus(value)` accepts either a window-title string or an integer process ID. The explicit `os.focus_title(title)` and `os.focus_process(pid)` variants are also available. Focus functions return `true` when the activation request succeeds and raise a runtime error when the target cannot be found or activated.

```actlang
os.open("texteditor");
os.focus_title("Untitled Document");
os.focus_process(12345);

keyboard.type_text("Hello from ActLang");
keyboard.press("ctrl");
keyboard.click("a");
keyboard.release("ctrl");

mouse.move_to(500, 300);
mouse.click("left");
mouse.scroll(-3);

var width = screen.width();
var height = screen.height();
stdlib.println("Display: ", width, "x", height);
```

The general-purpose standard library also includes filesystem access, path utilities, environment variables, process execution, random values, string helpers, mathematical functions, standard input/output, wall-clock time, and monotonic timers.

```actlang
timer.sleep(500);
var started = timer.now();
var output = process.run("echo", ["Hello"]);
stdlib.println(output.stdout);
stdlib.println("Elapsed: ", timer.elapsed(started), " ms");

fs.write("notes.txt", "ActLang");
stdlib.println(fs.read("notes.txt"));
stdlib.println(path.join(env.current_dir(), "notes.txt"));
stdlib.println(math.sqrt(81));
stdlib.println(string.upper("hello"));
stdlib.println(random.int(1, 10));

var data = json.parse("{\"enabled\":true}");
stdlib.println(json.stringify(data));
```

Window activation depends on the host desktop environment. On Linux, install `wmctrl`; it can only control windows exposed through X11/XWayland, not native Wayland windows. macOS may require Accessibility permission, and Windows may deny focus requests when the target process is elevated.

Input simulation depends on the host desktop environment and its permissions. Linux Wayland support is experimental and may require compositor or portal permissions.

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

- [x] Initial desktop automation APIs (keyboard, mouse, screen)
- [x] OS application launch and window activation
- [x] General-purpose standard library (math, strings, files, paths, environment, processes, random, time and timers)
- [ ] Windows support
- [ ] Runtime performance improvements
- [ ] Additional language features

## License

This project is currently under development.
