# Rufast Framework

Full-stack, cross-platform framework (Laravel DX, Rust core, Web/Desktop/Mobile).

## Build & Verify

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
```

## CLI

```sh
cargo run -p rufast-cli -- --help
```

## Structure

See `AGENTS.md` for roadmap and architecture decisions.
EOF