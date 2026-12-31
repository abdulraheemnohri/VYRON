# VYRON

A compact, experimental programming language implemented in Rust. VYRON starts with a small interpreter and a deliberately minimal repository layout.

## Status

**Early prototype (0.1.0).** The current implementation supports integer and string literals, variables, arithmetic, comments, and `print(...)`. It is an interpreter, not yet a native-code compiler.

## Requirements

- Rust stable toolchain (Cargo)

## Run

```sh
cargo run -- run examples/hello.vy
cargo run -- check examples/hello.vy
cargo run -- version
```

## Example

```vy
let language = "VYRON"
let version = 1
print("Hello from " + language)
print("Version: " + version)
print(10 + 20 * 2)
```

## Compact architecture

- `src/main.rs` — CLI, lexer, parser, values, evaluator, and runtime in one file.
- `examples/hello.vy` — runnable example.
- `blood.toml` — initial project manifest (legacy filename; the language identity is VYRON).

The implementation intentionally keeps the codebase small. Native compilation, static typing, functions, modules, async execution, and WebAssembly are planned, not currently implemented.

## License

MIT. See [LICENSE](LICENSE).
