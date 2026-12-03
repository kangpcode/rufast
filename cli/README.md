# rufast

![Rufast logo](../brand/logo-landscape.svg)

[![Crates.io](https://img.shields.io/crates/v/rufast.svg)](https://crates.io/crates/rufast)
[![Docs.rs](https://docs.rs/rufast/badge.svg)](https://docs.rs/rufast)

Full-stack, cross-platform framework (Rust core, Web/Desktop/Mobile).

Version: **0.4.16**

This crate ships the `rufast` CLI and the unified framework facade used by
generated projects.

## Quick Install (Rust / crates.io)

```sh
cargo install rufast
rufast new myapp --db sqlite            # alias: rufast create-project myapp
rufast new myapp --db sqlite --target web,desktop
cd myapp
cp .env.example .env
rufast key:generate
rufast update [--check]
rufast migrate:fresh --seed
rufast serve --host 127.0.0.1 --port 3000
```

One-liner:

```sh
cargo install rufast && rufast new myapp --db sqlite
```

## Targets

Choose at scaffold time with `--target`:
`web`, `desktop`, `mobile`, `all`, or comma combinations
(e.g. `web,desktop`).

## Common Commands

```sh
rufast doctor
rufast make:model User -m
rufast make:controller UserController --resource
rufast make:view welcome
rufast make:migration create_users_table
rufast migrate
rufast migrate:fresh --seed
rufast db:seed
rufast route:list --json
rufast compile --target all
rufast key:generate
rufast serve --host 127.0.0.1 --port 3000
```

Global flags: `--verbose`, `--quiet`, `--no-ansi`, `--json`.

## Publishing

Published to crates.io as `rufast`. Because `.cargo/config.toml` replaces
crates-io with the vendored `libs/crates`, publish with:

```sh
cargo publish-crates -p rufast   # or: ./scripts/publish.sh
```

## License

MIT OR Apache-2.0.
