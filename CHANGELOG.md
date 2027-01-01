## 0.18.0 — Native compiler subset

- Add `vyron emit-c` to generate C11 source for a documented int/bool language subset.
- Add `vyron build` to invoke a local C compiler and create a standalone native executable.
- Add a native compiler smoke-test example for CI.
- Unsupported language constructs fail explicitly; this is not yet a full-language native backend.

## 0.17.0 — Control-flow graph and backend foundation

- Add per-function and top-level basic-block CFG construction.
- Represent if/else branches, while/for loops, match dispatch, returns, break and continue with explicit terminators and edges.
- Validate block numbering, entry blocks, branch targets and duplicate function names.
- Add a native/WASM code-generation backend contract; no machine-code or WASM emitter is claimed.
- Add `vyron cfg <file.vy>` and CFG regression tests.
- Retain conservative constant folding via `vyron ir --optimize`.

## 0.17.0 — Conservative IR optimization

- Add recursive IR constant folding for checked integer arithmetic and comparisons.
- Fold boolean comparisons, conjunction/disjunction, and unary boolean/integer operators.
- Preserve overflow and division-by-zero operations rather than changing runtime error behavior.
- Add `vyron ir --optimize <file.vy>` and regression tests.
- Clarify that optimization does not yet generate native code or WebAssembly.

# Changelog

## 0.16.0 — Typed intermediate representation foundation

- Add a typed IR model for primitive, array, struct, enum and unknown types.
- Lower expressions and statements, including functions, control flow, collections, field/index access, structs, enums and match arms.
- Add `vyron ir <file.vy>` to print the lowered IR and `vyron ir --check <file.vy>` to validate it.
- Add IR regression tests.
- Clarify that native and source-to-WASM code generation remain future work.

# Changelog

## 0.15.1 — Static symbol checks and VM cleanup

- Detect unknown variable references and assignments while preserving values whose inferred type is not yet statically known.
- Add a regression test proving failed function parameter binding restores the VM scope stack.
- Keep all previous 0.15.0 static call, constructor, built-in and operator checks.


All notable changes to VYRON are documented here.

## 0.15.0 — Stronger static checking

- Validate statically known function argument types and call arity.
- Validate known built-in call arities and selected argument types, including integer math and string/array operations.
- Infer known built-in return types for statically decidable expressions.
- Fix zero-argument validation for `range` and `assert`.
- Detect incompatible statically known boolean, arithmetic and comparison operands.
- Reject unknown function, constructor and variable references; validate known struct constructor signatures.
- Track declared-but-not-statically-inferred values without inventing a type, preserving valid dynamic array and untyped parameter use.
- Reject statically known indexing of non-array values.
- Detect duplicate top-level declarations and duplicate function parameter names.
- Validate array index expression types and recursively inspect nested expressions.
- Add regression tests for the new diagnostics.


## 0.14.1 — Bug-fix and verification update

- Prevent the formatter from silently deleting source comments: formatting now refuses files containing line comments until comment-preserving formatting is supported.
- Add CI smoke checks for the example project's syntax/import validation and execution.
- Correct the compiler roadmap's current checker scope formatting and clarify version history in the README.

## 0.14.0 — Initial static checker

- Add a conservative static checker for statically identifiable primitive binding and assignment types, typed return expressions, and boolean conditions.
- Run static checks before file execution and in the check command.

## 0.13.0 — Formatter

- Add deterministic token-based formatting and check-only mode.

Earlier milestones are summarized in the README.
