# Rufast Framework

Full-stack, cross-platform framework (Laravel DX, Rust core, Web/Desktop/Mobile).

Version: **0.2.2**

## Crates

| Crate | Description |
|---|---|
| `rufast` | Facade crate + `rufast` CLI (scaffolding, compiling, migrating, building) |
| `rufast-core` | Unified Controller, error model, DB, validation, design tokens |
| `rufast-compiler` | `.fast` lexer/parser/AST/IR + Web/Desktop/Mobile backends |
| `rufast-server` | Axum server (views + action endpoints) |
| `rufast-desktop` | Tauri IPC bridge + vibrancy |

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

## Publishing

Crates are published to crates.io in dependency order (core → compiler → server → desktop → **rufast**).
Because `.cargo/config.toml` replaces crates-io with the vendored `libs/crates`, use the
`publish-crates` alias (adds `--registry crates.io`) or the helper script. Push a `v*` tag
(or run the **Publish** workflow) with the `CARGO_REGISTRY_TOKEN` secret set:

```sh
cargo login
cargo publish-crates -p rufast-core      # or: ./scripts/publish.sh
```