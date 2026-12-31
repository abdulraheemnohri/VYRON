# VYRON

**VYRON** is a compact, dependency-free experimental programming language implemented in Rust. Lexer, parser, interpreter, CLI, REPL and tests remain in one Rust source file.

## Current status — 0.4.0

Implemented:
- Lexer and recursive-descent parser
- Integer, string, boolean and dynamic array values
- Variables and assignment (`let` and `mut`)
- Array literals, nested arrays, zero-based indexing and indexed mutation
- Array utilities: `len`, `push`, `pop`, `range`, `contains`
- Runtime inspection: `type_of`
- Arithmetic, comparison and short-circuit logical operators
- Functions, parameters and return values
- `if / else` and `while`
- Built-ins: `print`, `str`
- Main-function entry point, REPL and execution limits
- Embedded unit tests for core behavior and error cases

Not implemented: static type checking/inference, enforcement of immutable `let`, structs/enums, modules, bytecode VM, optimizer, native machine-code or WebAssembly backend, async/concurrency, package manager, debugger, formatter and language server. These remain future milestones, not current features.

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
    numbers[1] = 25
    push(numbers, 40)
    print("sum = " + sum(numbers))
    print("contains 25 = " + contains(numbers, 25))
    print("kind = " + type_of(numbers))
}
```

Arrays are zero-indexed. Out-of-range, negative, non-integer and non-array indexing produce runtime errors. `range(end)` creates integers from zero up to (but excluding) `end`; `range(start, end)` uses the supplied start. Range creation is capped at 100,000 items. `pop` on an empty array returns `unit`.

## CLI

| Command | Description |
|---|---|
| `vyron run <file.vy>` | Execute a source file |
| `vyron check <file.vy>` | Validate lexical and syntactic structure |
| `vyron repl` | Start interactive mode |
| `vyron version` | Print version |
| `vyron help` | Show usage |

## Compact layout

- `src/main.rs` — all language implementation and tests.
- `examples/hello.vy` — runnable example.
- `vyron.toml` — project metadata.
- `Cargo.toml` — Rust package manifest.

## License

MIT. See [LICENSE](LICENSE).
