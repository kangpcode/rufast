# Rufast vs Other Frameworks

This comparison focuses on **capabilities** and **measured** performance.
Numbers must be collected on your own hardware; see `docs/BENCHMARKS.md`.

## Capability Matrix

| Capability | Rufast | Axum | Actix-web | Rocket | Laravel |
|---|---|---|---|---|---|
| Language | Rust | Rust | Rust | Rust | PHP |
| Web target | Yes | Yes | Yes | Yes | Yes |
| Desktop target (Tauri) | Yes | No | No | No | No |
| Mobile target (Flutter) | Yes | No | No | No | No |
| Single controller -> HTTP + IPC + Mobile | Yes | No | No | No | No |
| Template language (`.fast`) multi-backend | Yes | No | No | No | Blade |
| Design tokens -> CSS + Dart | Yes | No | No | No | No |
| Built-in CSRF endpoint | Yes | Manual | Manual | Manual | Yes |
| Structured 422 validation errors | Yes | Manual | Manual | Manual | Yes |
| Rate limiting middleware | Yes | Via tower | Via middleware | Via fairing | Yes |
| Security headers by default | Yes | Manual | Manual | Manual | Partial |
| Type export (TS/Dart) | Yes (specta) | Manual | Manual | Manual | No |
| Single binary deploy (web) | Yes | Yes | Yes | Yes | No |

## Performance

Rufast is built on Axum/Tokio, so its HTTP throughput is in the same
class as Axum. Overhead is limited to:
- View compilation (cached after first render).
- Unified action dispatch (validation + middleware).
- Security header injection.

Measure with `docs/BENCHMARKS.md`. Do not trust marketing numbers.

## Security

- Argon2id password hashing (application-level).
- JWT-based auth.
- CSRF tokens for web forms.
- CORS configurable.
- Rate limiting via `tower-governor`.
- Security headers: `X-Content-Type-Options`, `X-Frame-Options`,
  `Referrer-Policy`, CSP-ready.
- Internal error details are not leaked in production responses.

## Stability

- No `unwrap` on hot request paths except guarded fallbacks.
- Mutex poisoning handled with `unwrap_or_default`.
- Structured errors instead of panics.
- Connection pooling with timeouts.
