# Contributing to VYRON

## Requirements

- Stable Rust toolchain and Cargo
- Git

## Local verification

Run these commands before submitting changes:

```sh
cargo fmt --check
cargo test --locked
cargo run --locked -- check examples/hello.vy
cargo run --locked -- run examples/hello.vy
cargo build --release --locked
```

## Change requirements

- Keep runtime errors explicit and deterministic.
- Add regression tests for every bug fix.
- Do not advertise interpreter distribution as source-to-native compilation.
- Do not silently discard source text in formatter or tooling operations.
- Update README and CHANGELOG when user-visible behavior changes.
- Keep new dependencies justified; the current runtime is dependency-free.

## Reporting bugs

Include the VYRON version, operating system, minimal `.vy` input, command used, expected behavior and actual error/output. Never include secrets or private file contents.
