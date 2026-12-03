use crate::compile::{FsViewLoader, compile_web_with_auth};
use crate::{Ctx, Tokens, action, init};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{MethodFilter, get, on, post};
use axum::{Json, Router, body::Bytes};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub ctx: Ctx,
    pub csrf: std::sync::Arc<std::sync::Mutex<String>>,
}

/// Build the Axum app.
///
/// Routes are derived from the `ActionRegistry`: every action that declares
/// an `http = "METHOD /path"` metadata entry gets a real route honouring that
/// method. A generic `POST /api/{action}` fallback is always available so
/// actions can also be invoked by name.
pub fn build_app(ctx: Ctx) -> Router {
    init();
    let state = AppState {
        ctx,
        csrf: std::sync::Arc::new(std::sync::Mutex::new(Uuid::new_v4().to_string())),
    };

    let mut router: Router<AppState> = Router::new()
        .route("/", get(index_handler))
        .route("/assets/rufast-ui.css", get(stylesheet_handler))
        .route("/api/csrf", get(csrf_handler))
        .route("/api/{action}", post(action_handler))
        .route("/ws", get(crate::fastsocket::ws_handler))
        .route("/stream", get(crate::faststream::sse_handler));

    for meta in crate::list() {
        let Some(http) = meta.http else { continue };
        let Some((method, path)) = split_http(http) else {
            continue;
        };
        let Some(filter) = method_filter(method) else {
            continue;
        };
        let name = meta.name;
        let handler = move |State(state): State<AppState>,
                            headers: HeaderMap,
                            Query(query): Query<BTreeMap<String, String>>,
                            body: Bytes| async move {
            let payload = merge_payload(body, query);
            run_action(state, &headers, name, payload).await
        };
        router = router.route(&path, on(filter, handler));
    }

    router
        .layer(middleware::from_fn(security_headers))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

/// Start the HTTP server bound to `addr` (e.g. `"127.0.0.1:3000"`).
///
/// Gracefully shuts down on Ctrl+C / SIGTERM so in-flight requests can finish.
pub async fn serve(addr: &str, ctx: Ctx) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, build_app(ctx))
        .with_graceful_shutdown(shutdown_signal())
        .await
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = async { if let Some(s) = term.as_mut() { s.recv().await; } } => {},
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

async fn security_headers(req: Request<axum::body::Body>, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    // Technology fingerprint (detectable by Wappalyzer and similar tools).
    if let Ok(v) = HeaderValue::from_str(&format!("Rufast/{}", env!("CARGO_PKG_VERSION"))) {
        headers.insert(HeaderName::from_static("x-powered-by"), v);
    }
    if let Ok(v) = HeaderValue::from_str("Rufast-Rust") {
        headers.insert(HeaderName::from_static("server"), v);
    }
    resp
}

async fn csrf_handler(State(state): State<AppState>) -> Json<Value> {
    let token = state.csrf.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Json(serde_json::json!({ "token": token }))
}

async fn stylesheet_handler() -> impl IntoResponse {
    let tokens = Tokens::from_file("resources/design-tokens.json")
        .unwrap_or_else(|_| Tokens::default_builtin());
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        tokens.to_css_stylesheet(),
    )
}

async fn index_handler(
    State(state): State<AppState>,
) -> Result<Html<String>, (StatusCode, String)> {
    let template = [
        "resources/views/welcome.fast",
        "resources/views/index.fast",
        "resources/views/demo.fast",
    ]
    .iter()
    .find_map(|p| std::fs::read_to_string(p).ok())
    .unwrap_or_else(|| {
        r#"<Page><Heading>Rufast</Heading><Text>{{ $message }}</Text></Page>"#.to_string()
    });
    let compiled = compile_web_with_auth(
        &template,
        &FsViewLoader::default(),
        state.ctx.auth.is_some(),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let token = state.csrf.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let body = compiled
        .replace("{$message}", "Hello from Rufast")
        .replace("__RF_CSRF__", &token);
    let version = env!("CARGO_PKG_VERSION");
    let doc = format!(
        r#"<!DOCTYPE html>
<html lang="en" data-rufast-version="{version}">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <meta name="generator" content="Rufast v{version} (Astro)" />
  <title>Rufast Framework</title>
  <link rel="stylesheet" href="/assets/rufast-ui.css" />
</head>
<body>
{body}
<script>window.__RUFAST_VERSION__ = "{version}";</script>
<script>
document.addEventListener('click', async (e) => {{
  const btn = e.target.closest('[action]');
  if (!btn) return;
  const action = btn.getAttribute('action');
  const res = await fetch('/api/' + action, {{
    method: 'POST',
    headers: {{ 'Content-Type': 'application/json' }},
    body: '{{}}'
  }});
  const data = await res.json();
  let out = document.getElementById('rf-action-output');
  if (!out) {{
    out = document.createElement('pre');
    out.id = 'rf-action-output';
    out.className = 'rf-clay';
    btn.parentElement?.appendChild(out);
  }}
  out.textContent = JSON.stringify(data, null, 2);
}});
</script>
</body>
</html>"#
    );
    Ok(Html(doc))
}

async fn action_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(action_name): Path<String>,
    Json(payload): Json<Value>,
) -> Response {
    run_action(state, &headers, &action_name, payload).await
}

async fn run_action(state: AppState, headers: &HeaderMap, name: &str, payload: Value) -> Response {
    let request_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let mut req_ctx = state.ctx.clone();
    req_ctx.request_id = request_id.clone();

    let mut resp = match action::dispatch(req_ctx, name, payload).await {
        Ok(v) => (StatusCode::OK, Json(v)).into_response(),
        Err(e) => {
            let status =
                StatusCode::from_u16(e.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, Json(e.to_json(&request_id))).into_response()
        }
    };
    if let Ok(val) = HeaderValue::from_str(&request_id) {
        resp.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }
    resp
}

/// Merge empty/JSON body with URL query parameters (useful for GET routes).
fn merge_payload(bytes: Bytes, query: BTreeMap<String, String>) -> Value {
    let mut map = if bytes.is_empty() {
        Map::new()
    } else {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(m)) => m,
            Ok(other) => return other,
            Err(_) => Map::new(),
        }
    };
    for (k, v) in query {
        map.entry(k).or_insert(Value::String(v));
    }
    Value::Object(map)
}

/// Split `"GET /api/health/ping"` into `(Method, "/api/health/ping")`.
fn split_http(s: &str) -> Option<(Method, String)> {
    let (method, path) = s.split_once(' ')?;
    let method = Method::from_bytes(method.as_bytes()).ok()?;
    let path = path.trim().to_string();
    if path.is_empty() {
        return None;
    }
    Some((method, path))
}

/// Map an `http::Method` to the `MethodFilter` accepted by `axum::routing::on`.
fn method_filter(method: Method) -> Option<MethodFilter> {
    Some(match method {
        Method::GET => MethodFilter::GET,
        Method::POST => MethodFilter::POST,
        Method::PUT => MethodFilter::PUT,
        Method::PATCH => MethodFilter::PATCH,
        Method::DELETE => MethodFilter::DELETE,
        Method::HEAD => MethodFilter::HEAD,
        Method::OPTIONS => MethodFilter::OPTIONS,
        _ => return None,
    })
}
