# VYRON

**VYRON** is a compact, experimental programming language implemented in Rust. Its first milestone is a small, dependency-free interpreter with a deliberately minimal repository layout.

## Current status — 0.2.0

Implemented:
- Lexer and recursive-descent parser
- Integer, string and boolean values
- Variables and assignment (`let` and `mut`)
- Arithmetic, comparison and logical operators
- Functions, parameters and return values
- `if / else` and `while`
- Built-ins: `print`, `str`, `len`
- Main-function entry point
- Interactive REPL
- Execution and loop limits
- Embedded unit tests

Not implemented yet: static type checking, ownership/borrow checking as language features, structs/enums, modules, async/concurrency, package registry, debugger, native machine-code backend, and WebAssembly backend. Rust's own memory safety protects the interpreter implementation; that is not the same as a VYRON ownership type system.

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

## Example

```vy
fn factorial(n) {
    mut result = 1
    mut i = 1
    while i <= n {
        result = result * i
        i = i + 1
    }
    return result
}

fn main() {
    print("5! = " + factorial(5))
}
```

## CLI

| Command | Description |
|---|---|
| `vyron run <file.vy>` | Execute a source file |
| `vyron check <file.vy>` | Validate lexical and syntactic structure |
| `vyron repl` | Start interactive mode |
| `vyron version` | Print version |
| `vyron help` | Show usage |

## Compact architecture

The implementation is intentionally concentrated in **one Rust source file**:

- `src/main.rs` — CLI, lexer, parser, AST, interpreter, built-ins, REPL and tests.
- `examples/hello.vy` — runnable language example.
- `vyron.toml` — project metadata.
- `Cargo.toml` — Rust package manifest.

## Roadmap

1. Static types, type inference and diagnostics.
2. Structs, enums, arrays and modules.
3. Safer variable mutability and ownership rules.
4. Bytecode VM and optimizer.
5. Native backend and WebAssembly target.
6. Async runtime, standard library, formatter and language server.

These are planned milestones, not currently shipped capabilities.

## License

MIT. See [LICENSE](LICENSE).
