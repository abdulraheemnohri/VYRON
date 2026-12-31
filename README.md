# VYRON

**VYRON** is a compact, dependency-free experimental programming language implemented in Rust. The implementation intentionally keeps the compiler front end, interpreter, CLI, REPL and tests in one source file.

## Current status — 0.3.0

Implemented:
- Lexer and recursive-descent parser
- Integer, string, boolean and dynamic array values
- Variables and assignment (`let` and `mut`)
- Array literals, nested arrays and zero-based indexing
- Array built-ins: `len`, `push`, `pop`
- Arithmetic, comparison and short-circuit logical operators
- Functions, parameters and return values
- `if / else` and `while`
- Built-ins: `print`, `str`, `len`, `push`, `pop`
- Main-function entry point and interactive REPL
- Execution-step and loop-iteration limits
- Embedded unit tests for language behavior and runtime errors

Still planned: static type checking/inference, immutable-binding enforcement, structs/enums, modules, a bytecode VM, optimizer, native machine-code and WebAssembly backends, async/concurrency, package manager, debugger, formatter and language server. These are not shipped in 0.3.0.

## Requirements

- Rust stable toolchain with Cargo
- No third-party Rust dependencies

## Run

```sh
cargo run -- run examples/hello.vy
cargo run -- check examples/hello.vy
cargo run -- repl
cargo test
cargo build --release
```

## Language example

```vy
fn sum(values) {
    mut total = 0
    mut i = 0
    while i < len(values) {
        total = total + values[i]
        i = i + 1
    }
    return total
}

fn main() {
    mut numbers = [10, 20, 30]
    push(numbers, 40)
    print("sum = " + sum(numbers))
    print("last = " + pop(numbers))
    print(numbers)
}
```

Arrays are zero-indexed. Indexing a non-array, using a non-integer/negative index, or reading beyond the array length returns a runtime error. `pop` on an empty array returns `unit`.

## CLI

| Command | Description |
|---|---|
| `vyron run <file.vy>` | Execute a source file |
| `vyron check <file.vy>` | Validate lexical and syntactic structure |
| `vyron repl` | Start interactive mode |
| `vyron version` | Print version |
| `vyron help` | Show usage |

## Compact architecture

- `src/main.rs` — CLI, lexer, parser, AST, interpreter, arrays, built-ins, REPL and tests.
- `examples/hello.vy` — runnable language example.
- `vyron.toml` — project metadata.
- `Cargo.toml` — Rust package manifest.

## License

MIT. See [LICENSE](LICENSE).
