use crate::ui;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{delete, get, post},
    Router,
};
use fluxdl_core::{AddLinkRequest, AppConfig, DownloadManager, ManagerEvent, TaskId};
use fluxdl_shields::Shields;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Clone)]
pub struct ApiState {
    pub manager: DownloadManager,
    pub shields: Arc<RwLock<Shields>>,
    pub auth_token: String,
}

#[derive(Deserialize)]
pub struct TokenQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
pub struct DeleteQuery {
    #[serde(default)]
    delete_files: bool,
}

#[derive(Serialize)]
struct HealthResp {
    ok: bool,
    version: &'static str,
}

#[derive(Deserialize)]
struct ShieldsCheckReq {
    url: String,
    #[serde(default)]
    page_url: Option<String>,
}

pub fn is_loopback_origin(origin: &str) -> bool {
    let Some(rest) = origin.strip_prefix("http://") else {
        return false;
    };
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    if rest.contains('/') || rest.contains('@') || rest.contains('?') || rest.contains('#') {
        return false;
    }
    let (host, port_opt) = match rest.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (rest, None),
    };
    let host_ok = matches!(host.to_ascii_lowercase().as_str(), "127.0.0.1" | "localhost");
    let port_ok = port_opt
        .map(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(true);
    host_ok && port_ok
}

fn is_loopback_host_header(headers: &HeaderMap) -> bool {
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let h = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    matches!(h.as_str(), "127.0.0.1" | "localhost")
}

pub fn build_router(state: ApiState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin: &HeaderValue, _| {
            origin.to_str().map(is_loopback_origin).unwrap_or(false)
        }))
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PATCH,
            axum::http::Method::DELETE,
        ]);

    Router::new()
        .route("/", get(serve_ui))
        .route("/api/health", get(health))
        .route("/api/tasks", get(list_tasks).post(add_task))
        .route("/api/tasks/{id}/pause", post(pause_task))
        .route("/api/tasks/{id}/resume", post(resume_task))
        .route("/api/tasks/{id}", delete(delete_task))
        .route("/api/config", get(get_config).patch(update_config))
        .route("/api/shields/check", post(shields_check))
        .route("/api/ws", get(ws_handler))
        .layer(cors)
        .with_state(state)
}

async fn serve_ui(State(state): State<ApiState>, headers: HeaderMap) -> Response {
    if !is_loopback_host_header(&headers) {
        return (StatusCode::FORBIDDEN, "forbidden host").into_response();
    }
    let html = ui::INDEX_HTML.replace("__FLUXDL_TOKEN__", &state.auth_token);
    (
        [(header::CACHE_CONTROL, "no-store")],
        Html(html),
    )
        .into_response()
}

async fn health() -> Json<HealthResp> {
    Json(HealthResp {
        ok: true,
        version: env!("CARGO_PKG_VERSION"),
    })
}

fn is_authorized(headers: &HeaderMap, query_token: Option<&str>, expected: &str) -> bool {
    if let Some(auth) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            return constant_time_eq(token.trim().as_bytes(), expected.as_bytes());
        }
    }
    if let Some(tok) = query_token {
        return constant_time_eq(tok.trim().as_bytes(), expected.as_bytes());
    }
    false
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": "unauthorized" })),
    )
        .into_response()
}

async fn list_tasks(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
) -> Response {
    if !is_authorized(&headers, q.token.as_deref(), &state.auth_token) {
        return unauthorized();
    }
    Json(state.manager.list().await).into_response()
}

async fn add_task(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    Json(req): Json<AddLinkRequest>,
) -> Response {
    if !is_authorized(&headers, q.token.as_deref(), &state.auth_token) {
        return unauthorized();
    }
    match state.manager.add_link(req).await {
        Ok(task) => (StatusCode::CREATED, Json(task)).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

async fn pause_task(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(id): Path<TaskId>,
) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    match state.manager.pause(id).await {
        Ok(task) => Json(task).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

async fn resume_task(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(id): Path<TaskId>,
) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    match state.manager.resume(id).await {
        Ok(task) => Json(task).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

async fn delete_task(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Path(id): Path<TaskId>,
    Query(q): Query<DeleteQuery>,
) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    let _ = state.manager.remove(id, q.delete_files).await;
    Json(serde_json::json!({ "ok": true, "id": id })).into_response()
}

async fn get_config(State(state): State<ApiState>, headers: HeaderMap) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    let cfg = state.manager.config().await;
    Json(cfg).into_response()
}

async fn update_config(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Json(mut next): Json<AppConfig>,
) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    // Never let HTTP callers rotate the auth token or rebind the daemon port.
    let current = state.manager.config().await;
    next.auth_token = current.auth_token;
    next.port = current.port;
    match state.manager.update_config(next).await {
        Ok(cfg) => Json(cfg).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": err.to_string() })),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_cors_to_loopback_origins_only() {
        assert!(is_loopback_origin("http://127.0.0.1:7878"));
        assert!(is_loopback_origin("http://localhost:7878"));
        assert!(!is_loopback_origin("https://evil.example"));
        assert!(!is_loopback_origin("http://127.0.0.1.evil.example"));
        assert!(!is_loopback_origin("https://127.0.0.1:7878"));
    }
}

async fn shields_check(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Json(req): Json<ShieldsCheckReq>,
) -> Response {
    if !is_authorized(&headers, None, &state.auth_token) {
        return unauthorized();
    }
    let mut shields = state.shields.write().await;
    let decision = if let Some(page_url) = req.page_url {
        let blocked = shields.check_subresource(&req.url, &page_url, "other");
        serde_json::json!({ "url": req.url, "blocked": blocked })
    } else {
        serde_json::to_value(shields.evaluate_navigation(&req.url)).unwrap_or_default()
    };
    Json(decision).into_response()
}

async fn ws_handler(
    State(state): State<ApiState>,
    headers: HeaderMap,
    Query(q): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    if !is_authorized(&headers, q.token.as_deref(), &state.auth_token) {
        return unauthorized();
    }
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: ApiState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.manager.subscribe();

    let snapshot = ManagerEvent::Snapshot {
        tasks: state.manager.list().await,
    };
    if let Ok(text) = serde_json::to_string(&snapshot) {
        let _ = sender.send(Message::Text(text.into())).await;
    }

    let send_task = tokio::spawn(async move {
        while let Ok(evt) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&evt) {
                if sender.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }
    send_task.abort();
}
