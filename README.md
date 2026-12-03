# Rufast Framework

Full-stack, cross-platform framework (Laravel DX, Rust core, Web/Desktop/Mobile).

Version: **0.2.1**

## Crates

| Crate | Description |
|---|---|
| `rufast-core` | Unified Controller, error model, DB (SeaORM), validation, design tokens |
| `rufast-compiler` | `.fast` lexer/parser/AST/IR + Web/Desktop/Mobile backends |
| `rufast-server` | Axum server (views + action endpoints) |
| `rufast-desktop` | Tauri IPC bridge + vibrancy |
| `rufast-cli` | `rufast` command-line tool |

## Build & Verify

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

## CLI

```sh
cargo run -p rufast-cli -- --help
rufast new myapp --db sqlite
rufast migrate:fresh --seed
rufast compile --target all
```

## Structure

See `AGENTS.md` for roadmap and architecture decisions.

## License

MIT OR Apache-2.0.