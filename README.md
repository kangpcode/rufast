# Rufast Framework

![Rufast logo](brand/logo-landscape.svg)

[![Crates.io](https://img.shields.io/crates/v/rufast.svg)](https://crates.io/crates/rufast)
[![Docs.rs](https://docs.rs/rufast/badge.svg)](https://docs.rs/rufast)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

Full-stack, cross-platform framework (Rust core, Web/Desktop/Mobile).

Version: **0.4.24**

## Quick Install (Rust / crates.io)

Install the CLI from crates.io, then scaffold a project — the Rust-flavoured

```sh
cargo install rufast
rufast new myapp --db sqlite        # alias: rufast create-project myapp
# pilih target: --target web | desktop | mobile | all (default all), atau kombinasi: web,desktop
rufast new myapp --db sqlite --target web,desktop
cd myapp
cp .env.example .env
rufast key:generate
rufast update [--check]
rufast migrate:fresh --seed
rufast serve --host 127.0.0.1 --port 3000
```

One-liner (installs + scaffolds):

```sh
cargo install rufast && rufast new myapp --db sqlite
```

## Crate

Everything ships in a single crate, **`rufast`**:

| Crate | Contents |
|---|---|
| `rufast` | Unified Controller, error model, DB (SeaORM), validation, design tokens, `.fast` compiler (Web/Desktop/Mobile backends, `@include`/`@extends`/`@section`/`@yield`, `<x-…>` components with props/slots, auth-aware `@auth`/`@guest`, `@csrf`), Axum server (CSRF token endpoint, security headers), Tauri IPC bridge + vibrancy, middleware (auth/rate-limit), and the `rufast` CLI |

Dependencies live in `libs/crates` (no separate `vendor/` directory); see `.cargo/config.toml`.

## Build & Verify

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
```

## CLI

```sh
cargo run -p rufast -- --help
rufast new myapp --db sqlite
rufast serve --host 127.0.0.1 --port 3000
rufast migrate:fresh --seed
rufast compile --target all
```

Global flags: `--verbose`, `--quiet`, `--no-ansi`, `--json`.

## Structure

See `AGENTS.md` for roadmap and architecture decisions.

## Comparison & Benchmarks

- Feature matrix and security/stability notes: `docs/COMPARISON.md`
- Reproducible benchmark methodology: `docs/BENCHMARKS.md`

Rufast is built on Axum/Tokio; performance is in the same class as Axum.
All numbers must be measured on your own hardware — see the docs above.

## License

MIT OR Apache-2.0.

## Publishing

A single crate, **`rufast`**, is published to crates.io.
Because `.cargo/config.toml` replaces crates-io with the vendored `libs/crates`, use the
`publish-crates` alias (adds `--registry crates.io`) or the helper script. Push a `v*` tag
(or run the **Publish** workflow) with the `CARGO_REGISTRY_TOKEN` secret set:

```sh
cargo login
cargo publish-crates -p rufast           # or: ./scripts/publish.sh
```

Quick install after publishing:

```sh
cargo install rufast
```
