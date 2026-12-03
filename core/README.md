# rufast-core

Core of the [Rufast](https://github.com/kangpcode/rufast) full-stack, cross-platform framework.

Provides the transport-agnostic building blocks:

- **Unified Controller** (`Action` trait + `ActionRegistry`): one business function, callable via HTTP, Tauri IPC, or in-process.
- **Error model** (`RufastError`): maps to HTTP status codes and a Laravel-style `422` JSON body.
- **Database** (`Db`): SeaORM connection helpers (SQLite/Postgres/MySQL).
- **Validation**: `validator` integration with field → messages errors.
- **Design tokens**: parse `design-tokens.json` and generate CSS variables + a Dart `ThemeExtension`.

```rust
use rufast_core::{AppConfig, Ctx, Db, action, init};

init();
let db = Db::connect("sqlite::memory:").await?;
let ctx = Ctx::new(db, std::sync::Arc::new(AppConfig::default()), "req-1");
let out = action::dispatch(ctx, "health.ping", serde_json::json!({"message":"hi"})).await?;
```

License: MIT OR Apache-2.0.