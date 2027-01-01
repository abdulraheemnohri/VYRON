# VYRON compiler and ecosystem roadmap

This document separates working deliverables from compiler goals that still require implementation.

## Native source compiler (0.18.0)

`vyron emit-c <file.vy> [-o output.c]` lowers a constrained VYRON AST subset to C11. `vyron build <file.vy> [-o output]` writes a `.vyron.c` sidecar and invokes an installed C compiler to create a standalone host executable. Supported constructs: top-level functions, typed `int`/`bool` parameters and return annotations, integer/boolean literals and operators, local int/bool bindings, assignment, calls, `print`, `if/else`, `while`, `break`, `continue` and `return`. Unsupported features fail with a diagnostic rather than silently falling back to interpretation. Strings, arrays, structs, enums, imports, for-in, dynamic types and the complete standard library are not compiled yet. The backend uses C as a portable lowering target, not direct LLVM/Cranelift machine-code emission.

## Native distribution (CI configuration)

Tagged releases build the VYRON Rust CLI/runtime for:
- Windows x86_64 (MSVC): `vyron.exe`
- Linux x86_64 (GNU): `vyron`

These are native executables for running the current VYRON interpreter. They do **not** compile a `.vy` program into a standalone native executable.

## WebAssembly / WASI (build target)

CI builds the VYRON CLI as `wasm32-wasip1`. This is a WASI-hosted interpreter module. A WASI runtime is required, and filesystem access is subject to that runtime's preopened-directory permissions.

This is not yet a compiler backend that translates VYRON source programs into portable `.wasm` modules. Browser JavaScript bindings and a browser-hosted runtime are also not implemented.

## Current checker scope (0.15.1)

`vyron check` now performs an initial static pass after parsing and resolving local imports. It detects certain primitive binding/assignment mismatches, typed function argument and return mismatches where expression types are statically available, function arity errors, selected built-in argument type mismatches, unknown function/constructor and variable references, duplicate top-level declarations, boolean-condition mismatches, and incompatible known operator operands. Unknown expression types are not rejected by this pass; runtime checks remain authoritative. It is not yet flow-sensitive, exhaustive, or a complete language type system.

## Typed IR foundation (0.16.0)

The compiler now has a typed, inspectable IR and AST lowering for expressions, declarations, functions and structured control flow. `vyron ir file.vy` prints the current debug representation; `vyron ir --check file.vy` validates lowering. The IR is an internal compiler foundation, not executable bytecode and not a native/WASM backend. AST nodes do not yet carry source spans, so precise source-mapped diagnostics are still outstanding.

## CFG foundation (0.17.0)

The typed IR can now be lowered into basic blocks and explicit terminators for branches, loops, match dispatch, returns, break and continue. The CFG validator checks dense block IDs, valid entry blocks, edge targets and duplicate function names. `vyron cfg file.vy` prints the graph. Constant folding is available through `vyron ir --optimize`. A backend trait defines the native/WASM emission boundary, but no executable code generator exists yet.

## Remaining native compiler work

- Expand the backend to strings, arrays, structs, enums, imports and all standard-library operations.
- Add overflow/division semantics matching the interpreter and a runtime ABI.
- Add source spans, debug metadata and target-specific diagnostics.
- Add differential tests comparing interpreter and compiled-program output.
- Test Windows MSVC and GNU/Clang toolchains on actual runners.

## Required compiler architecture

Before source-to-native or source-to-WASM compilation, VYRON needs:
1. A documented, versioned language grammar and semantic rules.
2. Source spans and a typed intermediate representation (IR) with source locations.
3. A complete compile-time type checker and diagnostics (0.15 adds a conservative checker for statically decidable primitive cases and known call signatures).
4. A backend interface and runtime/standard-library ABI.
5. Native backend (LLVM or Cranelift evaluation) and target tests.
6. WASM/WASI backend, imports/exports policy and sandbox tests.

## Developer ecosystem acceptance criteria

- Package manager: project manifest, dependency resolution, lockfile, local/path dependencies, integrity checks and offline cache.
- Formatter: parser-aware formatting, deterministic output and check mode.
- Debugger: breakpoints, stepping, stack frames, variable inspection and debug metadata.
- Language server: diagnostics, completion, hover, go-to-definition and document symbols over LSP.
- Stable 1.0: language specification, compatibility policy, conformance suite, security review, reproducible release builds and migration notes.

These features must not be advertised as complete until their acceptance tests pass.


## IR optimization (0.17.0)

The IR inspection command now supports `vyron ir --optimize <file.vy>`. Its conservative recursive constant-folding pass handles checked integer arithmetic, integer comparisons, boolean comparisons, boolean conjunction/disjunction, and unary negation/not. Overflowing operations and division or remainder by zero remain as IR operations so runtime error behavior is not erased. This is an IR optimization pass only; it does not emit machine code or WebAssembly.
