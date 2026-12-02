//! The TaskBoard server: the JSON API under /api/tasks and the page in wwwroot.

pub mod config;
pub mod store;

use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Serialize;

use store::{NewTask, TaskStore};

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<TaskStore>,
    pub wwwroot: Arc<PathBuf>,
}

impl AppState {
    pub fn new(wwwroot: PathBuf) -> Self {
        Self { store: Arc::new(TaskStore::new()), wwwroot: Arc::new(wwwroot) }
    }
}

/// The page files, kept beside the crate.
pub fn default_wwwroot() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("wwwroot")
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/tasks", get(list).post(add))
        .route("/api/tasks/", get(list).post(add))
        .route("/api/tasks/export", get(export))
        .route("/api/tasks/{id}", get(get_one).delete(delete))
        .route("/api/tasks/{id}/toggle", post(toggle))
        .fallback(static_file)
        .layer(middleware::map_response(server_header))
        .with_state(state)
}

async fn server_header(mut response: Response) -> Response {
    response.headers_mut().insert(header::SERVER, HeaderValue::from_static("Kestrel"));
    response
}

fn json<T: Serialize>(status: StatusCode, value: &T) -> Response {
    let body = serde_json::to_vec(value).expect("tasks serialize");
    (status, [(header::CONTENT_TYPE, "application/json; charset=utf-8")], body).into_response()
}

fn empty(status: StatusCode) -> Response {
    status.into_response()
}

/// The `{id:int}` route constraint: anything else matches no route, so 404.
fn parse_id(raw: &str) -> Option<i32> {
    raw.trim().parse::<i32>().ok()
}

fn query_value<'a>(query: &'a [(String, String)], name: &str) -> Option<&'a str> {
    query.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

async fn list(State(state): State<AppState>, Query(query): Query<Vec<(String, String)>>) -> Response {
    let tasks = state.store.list(query_value(&query, "search"), query_value(&query, "status"));
    json(StatusCode::OK, &tasks)
}

async fn get_one(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match parse_id(&id).and_then(|id| state.store.get(id)) {
        Some(task) => json(StatusCode::OK, &task),
        None => empty(StatusCode::NOT_FOUND),
    }
}

fn is_json(headers: &HeaderMap) -> bool {
    let Some(value) = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()) else { return false };
    let mime = value.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    mime == "application/json" || (mime.starts_with("application/") && mime.ends_with("+json"))
}

async fn add(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
    if !is_json(&headers) {
        return empty(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let Ok(request) = NewTask::parse(&body) else { return empty(StatusCode::BAD_REQUEST) };
    match state.store.add(request.title.as_deref(), request.priority) {
        Some(task) => {
            let mut response = json(StatusCode::CREATED, &task);
            let location = HeaderValue::from_str(&format!("/api/tasks/{}", task.id)).expect("ascii");
            response.headers_mut().insert(header::LOCATION, location);
            response
        }
        // The old store fails on a null title after taking the id (Q-3: 500, body not compared).
        None => empty(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn toggle(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match parse_id(&id).and_then(|id| state.store.toggle(id)) {
        Some(task) => json(StatusCode::OK, &task),
        None => empty(StatusCode::NOT_FOUND),
    }
}

async fn delete(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let Some(id) = parse_id(&id) else { return empty(StatusCode::NOT_FOUND) };
    // Whether a task was found is ignored, as in the old handler.
    state.store.delete(id);
    empty(StatusCode::NO_CONTENT)
}

async fn export(State(state): State<AppState>) -> Response {
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=tasks.csv; filename*=UTF-8''tasks.csv"),
        ],
        state.store.export(),
    )
        .into_response()
}

fn resolve(root: &FsPath, path: &str) -> Option<PathBuf> {
    let relative = path.trim_start_matches('/');
    let relative = if relative.is_empty() { "index.html" } else { relative };
    let unsafe_part = |p: &str| p.is_empty() || p == "." || p == ".." || p.contains(['\\', ':', '%']);
    if relative.split('/').any(unsafe_part) {
        return None;
    }
    Some(root.join(relative))
}

fn content_type(file: &FsPath) -> Option<&'static str> {
    let ext = file.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "html" | "htm" => "text/html",
        "js" | "mjs" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "txt" => "text/plain",
        _ => return None,
    })
}

/// UseDefaultFiles + UseStaticFiles: files of wwwroot by name, index.html at /, 404 with no body otherwise.
async fn static_file(State(state): State<AppState>, method: Method, uri: Uri, headers: HeaderMap) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return empty(StatusCode::NOT_FOUND);
    }
    let Some(file) = resolve(&state.wwwroot, uri.path()) else { return empty(StatusCode::NOT_FOUND) };
    let Some(content_type) = content_type(&file) else { return empty(StatusCode::NOT_FOUND) };
    let Ok(meta) = std::fs::metadata(&file) else { return empty(StatusCode::NOT_FOUND) };
    if !meta.is_file() {
        return empty(StatusCode::NOT_FOUND);
    }
    let Ok(bytes) = std::fs::read(&file) else { return empty(StatusCode::NOT_FOUND) };

    // As Kestrel: last write time cut to seconds; ETag is its FILETIME xor the length, in hex.
    let secs = meta.modified().ok().and_then(|m| m.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let last_modified = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_secs(secs));
    let etag = format!("\"{:x}\"", ((secs + 11_644_473_600) * 10_000_000) ^ meta.len());

    let not_modified = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str());
    let mut response = if not_modified {
        empty(StatusCode::NOT_MODIFIED)
    } else {
        let mut r = Response::new(Body::from(bytes));
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
        r
    };
    let h = response.headers_mut();
    h.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    h.insert(header::ETAG, HeaderValue::from_str(&etag).expect("ascii"));
    h.insert(header::LAST_MODIFIED, HeaderValue::from_str(&last_modified).expect("ascii"));
    response
}
