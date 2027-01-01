# VYRON

**VYRON** is a compact, dependency-free experimental programming language implemented in Rust. Lexer, parser, interpreter, CLI, REPL and tests remain in one Rust source file.

## Current status — 0.18.0

**Cross-platform distribution pipeline:** GitHub Actions is configured to build the native VYRON CLI for Windows x86_64 and Linux x86_64, and to build a WASI-hosted VYRON CLI module for `wasm32-wasip1`. Tagged releases publish these build artifacts. These release artifacts package the VYRON interpreter/runtime. Separately, `vyron build` compiles the documented integer/boolean subset of `.vy` programs into standalone host executables; browser WebAssembly source compilation remains future work. See [the compiler and ecosystem roadmap](docs/COMPILER-ROADMAP.md).

Implemented:
- Lexer and recursive-descent parser
- Integer, string, boolean and dynamic array values
- Immutable `let` and mutable `mut` bindings with runtime enforcement
- Binding type annotations (`int`, `string`, `bool`, `array`, `unit`) and inferred binding types
- Type-safe reassignment: a binding retains its declared or inferred type
- Typed function parameters and return annotations, e.g. `fn add(a: int, b: int) -> int`
- Struct declarations with typed fields, positional constructors, field reads and field mutation
- Enum declarations, named variants, enum values and `match` pattern matching with wildcard fallback
- Relative local source imports, recursive dependency loading, duplicate-import suppression and import-cycle detection
- Array literals, nested arrays, zero-based indexing and indexed mutation
- Array utilities: `len`, `push`, `pop`, `range`, `contains`
- Runtime inspection: `type_of`
- Arithmetic, comparison and short-circuit logical operators
- Functions, parameters and return values
- `if / else`, `while`, array-based `for`, `break` and `continue`
- Built-ins: `print`, `str`, `assert`, `abs`, `min`, `max`, `upper`, `lower`, `trim`, `reverse`, `is_empty`, `starts_with`, `ends_with`, `replace`, `split`, `join`
- Main-function entry point, REPL and execution limits
- Embedded unit tests for core behavior, formatter determinism and error cases
- Typed IR lowering with validation and conservative constant-folding (`vyron ir --optimize`)
- Control-flow graph construction and validation (`vyron cfg`) with explicit branch, loop, match and return terminators
- Native C source backend for an explicitly limited integer/boolean subset; `vyron emit-c` emits C11 and `vyron build` invokes an installed C compiler to produce a standalone executable
- Deterministic source formatter with write mode and check-only mode
- Static checks for primitive binding/assignment types, typed function argument and return expressions, function arity, known built-in argument types, unknown function/constructor and variable references, duplicate top-level declarations, boolean conditions and known operator combinations
- Formatter refuses to rewrite files containing `//` comments until comment-preserving formatting is implemented

Version 0.11 added `assert`, `abs`, `min` and `max`. Version 0.12 added string and collection helpers: `upper`, `lower`, `trim`, `reverse`, `is_empty`, `starts_with`, `ends_with`, `replace`, `split` and `join`. `split` returns an array of strings; `join` accepts an array containing only strings. Empty split separators and invalid argument types return errors.

VYRON 0.16 adds a typed, deterministic intermediate representation (IR) with lowering for literals, variables, operators, calls, arrays, indexing, fields, functions, structs, enums, returns and structured control flow. Use `vyron ir <file.vy>` to inspect it and `vyron ir --check <file.vy>` to validate lowering. The IR is a compiler foundation only: there is no native or source-to-WASM code generator yet.

Not implemented yet: complete flow-sensitive type checking, generic and collection-element types, enum/struct type inference in the checker, full control-flow return analysis, module namespaces and visibility controls, bytecode VM, optimizer, full-language native backend (current C backend supports a subset only), source-to-WebAssembly backend, async/concurrency, package manager, debugger and language server. The 0.15 checker is deliberately conservative: expressions it cannot determine statically are left to existing runtime checks. These remain future milestones, not current features.

## Project documentation

- [Language guide](docs/LANGUAGE-GUIDE.md)
- [Compiler and ecosystem roadmap](docs/COMPILER-ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [Contributing guide](CONTRIBUTING.md)

## Requirements

- Rust stable toolchain with Cargo
- No third-party Rust dependencies

## Run

```sh
cargo run -- run examples/hello.vy
cargo run -- build examples/native_hello.vy -o target/native-hello
cargo run -- check examples/hello.vy
cargo run -- repl
cargo run -- fmt examples/hello.vy
cargo run -- fmt --check examples/hello.vy
cargo test
cargo build --release
```

## Language example

```vy
struct Point { x: int, y: int }
enum State { Ready, Running, Stopped }

fn main() {
    let origin = Point(0, 0)
    print(origin.x)

    let state = State.Running
    match state {
        State.Ready => { print("ready") }
        State.Running => { print("running") }
        _ => { print("stopped") }
    }
}
```

Struct fields are declared with primitive type annotations and initialized positionally, for example `Point(10, 20)`. Fields can be read with dot access and updated with assignment. Enums currently contain unit variants (no payload). A variant is referenced as `State.Running`. A `match` arm uses `VariantType.VariantName => { ... }`; `_` is the wildcard fallback. Matching is checked at runtime, and a missing matching arm without a wildcard produces a runtime error. A top-level `import "math.vy"` loads a local source file relative to the importing file. Imported declarations are merged into the current global scope; namespace aliases, visibility modifiers and package registries are not implemented yet.
## CLI

| Command | Description |
|---|---|
| `vyron run <file.vy>` | Execute a source file |
| `vyron build <file.vy> [-o output]` | Compile the supported subset into a standalone native executable using an installed C compiler |
| `vyron emit-c <file.vy> [-o output.c]` | Emit portable C11 source without compiling it |
| `vyron check <file.vy>` | Validate syntax/imports and statically decidable types |
| `vyron ir <file.vy>` | Print typed intermediate representation |
| `vyron ir --check <file.vy>` | Validate IR lowering |
| `vyron ir --optimize <file.vy>` | Print constant-folded IR |
| `vyron cfg <file.vy>` | Print validated control-flow graph |
| `vyron fmt <file.vy>` | Format a source file in place |
| `vyron fmt --check <file.vy>` | Check formatting without writing |
| `vyron repl` | Start interactive mode |
| `vyron version` | Print version |
| `vyron help` | Show usage |

### Native compiler subset (0.18)

The first native backend accepts function-only modules, typed `int`/`bool` parameters, integer/boolean expressions, local bindings and assignments, function calls, `print`, `if/else`, `while`, `break`, `continue` and `return`. It currently rejects strings, arrays, structs, enums, imports, `for-in`, dynamic values and unsupported built-ins. It emits C11 and requires `cc`, `clang` or `gcc` on Unix-like systems; Windows supports MSVC `cl`, `clang` or `gcc` when available on `PATH`. This is a real standalone native compilation path for the supported subset, not full VYRON language coverage.

## Compact layout

- `src/main.rs` — all language implementation and tests.
- `examples/hello.vy` — runnable example.
- `vyron.toml` — project metadata.
- `Cargo.toml` — Rust package manifest.

## License

MIT. See [LICENSE](LICENSE).
