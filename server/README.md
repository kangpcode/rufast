# rufast-server

Axum server for the [Rufast](https://github.com/kangpcode/rufast) framework.

- Serves compiled `.fast` views.
- Exposes every registered action as an HTTP endpoint, honouring the `http = "METHOD /path"` metadata from the `ActionRegistry`.
- Provides a generic `POST /api/{action}` fallback.
- Laravel-style JSON errors with correct status codes.

```rust
let app = rufast_server::build_app(ctx);
// axum::serve(listener, app)
```

License: MIT OR Apache-2.0.