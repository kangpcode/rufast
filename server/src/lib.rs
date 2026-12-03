use axum::routing::MethodFilter;
use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, State},
    http::{Method, StatusCode},
    response::Html,
    routing::{get, on, post},
};
use rufast_compiler::compile_web;
use rufast_core::{Ctx, action, init};
use serde_json::Value;
use tower_http::cors::CorsLayer;

#[derive(Clone)]
pub struct AppState {
    pub ctx: Ctx,
}

/// Build the Axum app.
///
/// Routes are derived from the `ActionRegistry`: every action that declares
/// an `http = "METHOD /path"` metadata entry gets a real route honouring that
/// method. A generic `POST /api/{action}` fallback is always available so
/// actions can also be invoked by name.
pub fn build_app(ctx: Ctx) -> Router {
    init();
    let state = AppState { ctx };

    let mut router: Router<AppState> = Router::new()
        .route("/", get(index_handler))
        .route("/api/{action}", post(action_handler));

    for meta in rufast_core::list() {
        let Some(http) = meta.http else { continue };
        let Some((method, path)) = split_http(http) else {
            continue;
        };
        let Some(filter) = method_filter(method) else {
            continue;
        };
        let name = meta.name;
        let handler = move |State(state): State<AppState>, body: Bytes| async move {
            run_action(state, name, parse_body(body)).await
        };
        router = router.route(&path, on(filter, handler));
    }

    router.layer(CorsLayer::permissive()).with_state(state)
}

async fn index_handler(
    State(_state): State<AppState>,
) -> Result<Html<String>, (StatusCode, String)> {
    // Render a real view if present, otherwise fall back to a built-in page.
    let template = ["resources/views/welcome.fast", "resources/views/index.fast"]
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_else(|| {
            r#"<Page><Heading>Rufast</Heading><Text>{{ $message }}</Text></Page>"#.to_string()
        });
    let html = compile_web(&template)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    // Replace interpolation placeholder with a static message for the demo page.
    let html = html.replace("{$message}", "Hello from Rufast");
    Ok(Html(html))
}

async fn action_handler(
    State(state): State<AppState>,
    Path(action_name): Path<String>,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    run_action(state, &action_name, payload).await
}

async fn run_action(state: AppState, name: &str, payload: Value) -> (StatusCode, Json<Value>) {
    match action::dispatch(state.ctx.clone(), name, payload).await {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => {
            let status =
                StatusCode::from_u16(e.status_code()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, Json(e.to_json(&state.ctx.request_id)))
        }
    }
}

/// Parse a body that may be empty (GET) or a JSON object.
fn parse_body(bytes: Bytes) -> Value {
    if bytes.is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| serde_json::json!({}))
    }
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
