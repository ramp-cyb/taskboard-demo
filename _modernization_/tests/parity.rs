//! One test per parity case (PC-1 to PC-37), each on a fresh server: the seeded state, next id 4.

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use taskboard::{app, default_wwwroot, AppState};
use tower::ServiceExt;

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("JSON body")
    }
    fn header(&self, name: header::HeaderName) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }
    fn assert_empty(&self, status: StatusCode) {
        assert_eq!(self.status, status);
        assert!(self.body.is_empty());
        assert_eq!(self.header(header::CONTENT_TYPE), None);
    }
}

fn server() -> Router {
    app(AppState::new(default_wwwroot()))
}

async fn send(app: &Router, method: &str, uri: &str, content_type: Option<&str>, body: &str) -> Answer {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(ct) = content_type {
        request = request.header(header::CONTENT_TYPE, ct);
    }
    let response = app.clone().oneshot(request.body(Body::from(body.to_owned())).unwrap()).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = response.into_body().collect().await.unwrap().to_bytes().to_vec();
    Answer { status, headers, body }
}

async fn get(app: &Router, uri: &str) -> Answer {
    send(app, "GET", uri, None, "").await
}

async fn post(app: &Router, uri: &str) -> Answer {
    send(app, "POST", uri, None, "").await
}

async fn delete(app: &Router, uri: &str) -> Answer {
    send(app, "DELETE", uri, None, "").await
}

async fn add(app: &Router, body: Value) -> Answer {
    send(app, "POST", "/api/tasks", Some("application/json"), &body.to_string()).await
}

/// Checks createdAt as NR-2/NR-5 do, then leaves it out so the rest compares by value.
fn strip(mut v: Value) -> Value {
    let check = |t: &mut Value| {
        let created = t.as_object_mut().unwrap().remove("createdAt").unwrap();
        let s = created.as_str().unwrap();
        assert!(s.ends_with('Z') && s.len() >= 20 && s.len() <= 28, "createdAt {s}");
    };
    match &mut v {
        Value::Array(items) => items.iter_mut().for_each(check),
        other => check(other),
    }
    v
}

fn task(id: i64, title: &str, priority: &str, done: bool) -> Value {
    json!({ "id": id, "title": title, "priority": priority, "isDone": done })
}

fn seeded() -> Vec<Value> {
    vec![
        task(1, "Prepare the client demo", "High", false),
        task(2, "Review open pull requests", "Medium", false),
        task(3, "Update the README", "Low", false),
    ]
}

fn assert_json(answer: &Answer, status: StatusCode, expected: Value) {
    assert_eq!(answer.status, status);
    assert_eq!(answer.header(header::CONTENT_TYPE), Some("application/json; charset=utf-8"));
    assert_eq!(strip(answer.json()), expected);
}

#[tokio::test]
async fn pc01_list_seeded() {
    assert_json(&get(&server(), "/api/tasks").await, StatusCode::OK, json!(seeded()));
}

#[tokio::test]
async fn pc02_search_ignores_case() {
    assert_json(&get(&server(), "/api/tasks?search=PREPARE").await, StatusCode::OK, json!([seeded()[0]]));
}

#[tokio::test]
async fn pc03_search_no_match() {
    assert_json(&get(&server(), "/api/tasks?search=no-matching-task").await, StatusCode::OK, json!([]));
}

#[tokio::test]
async fn pc04_empty_search() {
    assert_json(&get(&server(), "/api/tasks?search=").await, StatusCode::OK, json!(seeded()));
}

#[tokio::test]
async fn pc05_whitespace_search() {
    assert_json(&get(&server(), "/api/tasks?search=%20%20").await, StatusCode::OK, json!(seeded()));
}

#[tokio::test]
async fn pc06_completed_none_done() {
    assert_json(&get(&server(), "/api/tasks?status=completed").await, StatusCode::OK, json!([]));
}

#[tokio::test]
async fn pc07_active() {
    let app = server();
    assert_json(&post(&app, "/api/tasks/2/toggle").await, StatusCode::OK, task(2, "Review open pull requests", "Medium", true));
    let s = seeded();
    assert_json(&get(&app, "/api/tasks?status=active").await, StatusCode::OK, json!([s[0], s[2]]));
}

#[tokio::test]
async fn pc08_status_in_capitals() {
    let app = server();
    post(&app, "/api/tasks/2/toggle").await;
    assert_json(&get(&app, "/api/tasks?status=COMPLETED").await, StatusCode::OK, json!([task(2, "Review open pull requests", "Medium", true)]));
}

#[tokio::test]
async fn pc09_unknown_status() {
    let app = server();
    post(&app, "/api/tasks/2/toggle").await;
    let mut s = seeded();
    s[1]["isDone"] = json!(true);
    assert_json(&get(&app, "/api/tasks?status=bogus").await, StatusCode::OK, json!(s));
}

#[tokio::test]
async fn pc10_status_and_search() {
    let app = server();
    post(&app, "/api/tasks/1/toggle").await;
    let s = seeded();
    assert_json(&get(&app, "/api/tasks?status=active&search=re").await, StatusCode::OK, json!([s[1], s[2]]));
}

#[tokio::test]
async fn pc11_ids_not_reused() {
    let app = server();
    delete(&app, "/api/tasks/3").await.assert_empty(StatusCode::NO_CONTENT);
    let added = add(&app, json!({ "title": "Water the plants", "priority": "Low" })).await;
    assert_eq!(added.header(header::LOCATION), Some("/api/tasks/4"));
    assert_json(&added, StatusCode::CREATED, task(4, "Water the plants", "Low", false));
    let s = seeded();
    assert_json(&get(&app, "/api/tasks").await, StatusCode::OK, json!([s[0], s[1], task(4, "Water the plants", "Low", false)]));
}

#[tokio::test]
async fn pc12_get_one() {
    assert_json(&get(&server(), "/api/tasks/1").await, StatusCode::OK, seeded()[0].clone());
}

#[tokio::test]
async fn pc13_get_unknown() {
    get(&server(), "/api/tasks/99999").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pc14_get_non_integer() {
    get(&server(), "/api/tasks/abc").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pc15_add_and_read_back() {
    let app = server();
    let added = add(&app, json!({ "title": "Write tests", "priority": "High" })).await;
    assert_eq!(added.header(header::LOCATION), Some("/api/tasks/4"));
    let first = added.json();
    assert_json(&added, StatusCode::CREATED, task(4, "Write tests", "High", false));
    let read = get(&app, "/api/tasks/4").await;
    assert_eq!(read.status, StatusCode::OK);
    assert_eq!(read.json(), first);
}

#[tokio::test]
async fn pc16_default_priority() {
    assert_json(&add(&server(), json!({ "title": "No priority given" })).await, StatusCode::CREATED, task(4, "No priority given", "Medium", false));
}

#[tokio::test]
async fn pc17_title_trimmed() {
    assert_json(&add(&server(), json!({ "title": "   Buy milk   ", "priority": "Low" })).await, StatusCode::CREATED, task(4, "Buy milk", "Low", false));
}

#[tokio::test]
async fn pc18_empty_title() {
    assert_json(&add(&server(), json!({ "title": "", "priority": "Medium" })).await, StatusCode::CREATED, task(4, "", "Medium", false));
}

#[tokio::test]
async fn pc19_lower_case_priority() {
    assert_json(&add(&server(), json!({ "title": "Lower-case priority", "priority": "high" })).await, StatusCode::CREATED, task(4, "Lower-case priority", "High", false));
}

#[tokio::test]
async fn pc20_numeric_priority() {
    assert_json(&add(&server(), json!({ "title": "Numeric priority", "priority": 2 })).await, StatusCode::CREATED, task(4, "Numeric priority", "High", false));
}

#[tokio::test]
async fn pc21_unknown_priority() {
    let app = server();
    add(&app, json!({ "title": "Bad priority", "priority": "Urgent" })).await.assert_empty(StatusCode::BAD_REQUEST);
    assert_json(&get(&app, "/api/tasks").await, StatusCode::OK, json!(seeded()));
}

#[tokio::test]
async fn pc22_malformed_json() {
    send(&server(), "POST", "/api/tasks", Some("application/json"), "{\"title\": \"Broken\",").await.assert_empty(StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn pc23_plain_text() {
    send(&server(), "POST", "/api/tasks", Some("text/plain"), "Plain text task").await.assert_empty(StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn pc24_missing_title_uses_an_id() {
    let app = server();
    add(&app, json!({ "priority": "Low" })).await.assert_empty(StatusCode::INTERNAL_SERVER_ERROR);
    let added = add(&app, json!({ "title": "After the failure", "priority": "Low" })).await;
    assert_eq!(added.header(header::LOCATION), Some("/api/tasks/5"));
    assert_json(&added, StatusCode::CREATED, task(5, "After the failure", "Low", false));
}

#[tokio::test]
async fn pc25_null_title() {
    add(&server(), json!({ "title": null, "priority": "High" })).await.assert_empty(StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn pc26_toggle_kept() {
    let app = server();
    let done = task(3, "Update the README", "Low", true);
    assert_json(&post(&app, "/api/tasks/3/toggle").await, StatusCode::OK, done.clone());
    assert_json(&get(&app, "/api/tasks/3").await, StatusCode::OK, done);
}

#[tokio::test]
async fn pc27_toggle_twice() {
    let app = server();
    assert_json(&post(&app, "/api/tasks/1/toggle").await, StatusCode::OK, task(1, "Prepare the client demo", "High", true));
    assert_json(&post(&app, "/api/tasks/1/toggle").await, StatusCode::OK, task(1, "Prepare the client demo", "High", false));
}

#[tokio::test]
async fn pc28_toggle_unknown() {
    post(&server(), "/api/tasks/99999/toggle").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pc29_delete() {
    let app = server();
    delete(&app, "/api/tasks/2").await.assert_empty(StatusCode::NO_CONTENT);
    get(&app, "/api/tasks/2").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pc30_delete_unknown() {
    delete(&server(), "/api/tasks/99999").await.assert_empty(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn pc31_delete_non_integer() {
    delete(&server(), "/api/tasks/abc").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn pc32_export_empty() {
    let app = server();
    for id in 1..=3 {
        delete(&app, &format!("/api/tasks/{id}")).await.assert_empty(StatusCode::NO_CONTENT);
    }
    let csv = get(&app, "/api/tasks/export").await;
    assert_eq!(csv.status, StatusCode::OK);
    assert_eq!(csv.header(header::CONTENT_TYPE), Some("text/csv; charset=utf-8"));
    assert_eq!(csv.header(header::CONTENT_DISPOSITION), Some("attachment; filename=tasks.csv; filename*=UTF-8''tasks.csv"));
    assert_eq!(csv.body, b"Id,Title,Priority,Done,Created\r\n");
}

#[tokio::test]
async fn export_lists_tasks_with_crlf_and_quotes() {
    let app = server();
    add(&app, json!({ "title": "a, \"b\"\nc", "priority": "Low" })).await;
    post(&app, "/api/tasks/1/toggle").await;
    let text = String::from_utf8(get(&app, "/api/tasks/export").await.body).unwrap();
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "Id,Title,Priority,Done,Created");
    assert!(lines[1].starts_with("1,Prepare the client demo,High,True,"));
    assert_eq!(lines[1].rsplit(',').next().unwrap().len(), 28, "seven fractional digits");
    assert!(text.contains("4,\"a, \"\"b\"\"\nc\",Low,False,"));
    assert!(text.ends_with("\r\n"));
}

fn recorded_text(case: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".neobot/parity/recordings").join(format!("{case}.json"));
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["passes"][0]["steps"][0]["answer"]["body"]["text"].as_str().unwrap().to_owned()
}

async fn assert_static(uri: &str, case: &str, content_type: &str) {
    let answer = get(&server(), uri).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.header(header::CONTENT_TYPE), Some(content_type));
    assert_eq!(answer.header(header::ACCEPT_RANGES), Some("bytes"));
    let etag = answer.header(header::ETAG).unwrap();
    assert!(etag.len() > 2 && etag.starts_with('"') && etag.ends_with('"') && etag[1..etag.len() - 1].chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert!(answer.header(header::LAST_MODIFIED).unwrap().ends_with(" GMT"));
    assert_eq!(String::from_utf8(answer.body).unwrap(), recorded_text(case));
}

#[tokio::test]
async fn pc33_home_page() {
    assert_static("/", "PC-33", "text/html").await;
}

#[tokio::test]
async fn pc34_app_js() {
    assert_static("/app.js", "PC-34", "text/javascript").await;
}

#[tokio::test]
async fn pc35_styles_css() {
    assert_static("/styles.css", "PC-35", "text/css").await;
}

#[tokio::test]
async fn pc36_index_html() {
    assert_static("/index.html", "PC-36", "text/html").await;
}

#[tokio::test]
async fn pc37_missing_file() {
    get(&server(), "/missing.txt").await.assert_empty(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn every_answer_says_server_kestrel() {
    let app = server();
    for answer in [get(&app, "/api/tasks").await, get(&app, "/api/tasks/abc").await, get(&app, "/").await, delete(&app, "/api/tasks/9").await] {
        assert_eq!(answer.header(header::SERVER), Some("Kestrel"));
    }
}
