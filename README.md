# VYRON

**VYRON** is a compact, dependency-free experimental programming language implemented in Rust. Lexer, parser, interpreter, CLI, REPL and tests remain in one Rust source file.

## Current status — 0.9.0

Implemented:
- Lexer and recursive-descent parser
- Integer, string, boolean and dynamic array values
- Immutable `let` and mutable `mut` bindings with runtime enforcement
- Binding type annotations (`int`, `string`, `bool`, `array`, `unit`) and inferred binding types
- Type-safe reassignment: a binding retains its declared or inferred type
- Typed function parameters and return annotations, e.g. `fn add(a: int, b: int) -> int`
- Struct declarations with typed fields, positional constructors, field reads and field mutation
- Enum declarations, named variants, enum values and `match` pattern matching with wildcard fallback
- Array literals, nested arrays, zero-based indexing and indexed mutation
- Array utilities: `len`, `push`, `pop`, `range`, `contains`
- Runtime inspection: `type_of`
- Arithmetic, comparison and short-circuit logical operators
- Functions, parameters and return values
- `if / else`, `while`, array-based `for`, `break` and `continue`
- Built-ins: `print`, `str`
- Main-function entry point, REPL and execution limits
- Embedded unit tests for core behavior and error cases

Not implemented yet: modules/imports, compile-time static type checking, generic and collection-element types, bytecode VM, optimizer, native machine-code or WebAssembly backend, async/concurrency, package manager, debugger, formatter and language server. These remain future milestones, not current features.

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

Use annotations such as `let age: int = 25` or `mut title: string = "VYRON"`. Without an annotation, the binding type is inferred from its initial value. Reassignment must preserve that type. Supported binding types are `int`, `string`, `bool`, `array` and `unit`; array element types remain dynamic. Function arguments and return values are checked during interpretation. These checks currently happen during interpretation, not in a full compile-time type checker. `for name in array { ... }` iterates over an array snapshot. Loop variables and function parameters are immutable. Use `mut` for reassignment; `let` cannot be reassigned. `break` and `continue` work inside `for` and `while` loops. Arrays are zero-indexed. Out-of-range, negative, non-integer and non-array indexing produce runtime errors. `range(end)` creates integers from zero up to (but excluding) `end`; `range(start, end)` uses the supplied start. Range creation is capped at 100,000 items. `pop` on an empty array returns `unit`.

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
