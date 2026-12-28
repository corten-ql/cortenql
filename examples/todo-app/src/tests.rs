//! The requests that the page makes, sent to the router.
use axum::body::{to_bytes, Body};
use axum::http::{HeaderValue, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::*;

const PAGE_SCRIPT: &str = include_str!("../static/app.js");

async fn send(router: &Router, mut request: Request<Body>) -> String {
    request.headers_mut().insert("host", HeaderValue::from_static("localhost:8080"));
    let response = router.clone().oneshot(request).await.unwrap();
    assert_eq!(StatusCode::OK, response.status());
    String::from_utf8(to_bytes(response.into_body(), usize::MAX).await.unwrap().to_vec()).unwrap()
}
/// Sends an operation of the page, which is the text in quotes after `const NAME = `.
async fn run(router: &Router, name: &str, variables: Value) -> Value {
    let (_, text) = PAGE_SCRIPT.split_once(&format!("const {name} = ")).unwrap();
    let query = text[1..].split(&text[..1]).next().unwrap();
    let body = Body::from(json!({ "query": query, "variables": variables }).to_string());
    let request = Request::post("/graphql").header("content-type", "application/json").body(body).unwrap();
    serde_json::from_str(&send(router, request).await).unwrap()
}

#[tokio::test]
async fn the_page_and_its_files_are_served() {
    let router = server::router(create_cortenql().await.unwrap());
    for (path, text) in [
        ("/", "<script src=\"/app.js\""),
        ("/app.js", "fetch(\"/graphql\""),
        ("/style.css", "#error"),
        ("/favicon.svg", "<svg"),
        ("/graphiql", "GraphiQL"),
    ] {
        let content = send(&router, Request::get(path).body(Body::empty()).unwrap()).await;
        assert!(content.contains(text), "{path}");
    }
}

#[tokio::test]
async fn tasks_are_added_and_changed() {
    let router = server::router(create_cortenql().await.unwrap());
    let added = run(&router, "ADD_TASK", json!({ "title": " Read the README " })).await;
    let id = &added["data"]["addTask"]["id"];
    run(&router, "UPDATE_TASK", json!({ "id": id, "isDone": true })).await;
    let updated = run(&router, "UPDATE_TASK", json!({ "id": id, "title": "Read it" })).await;
    assert_eq!(json!({ "data": { "updateTask": { "id": id } } }), updated);

    let tasks = run(&router, "TASKS", json!({})).await;
    assert_eq!("2 of 4 done", tasks["data"]["progress"]);
    assert_eq!(json!({ "id": id, "title": "Read it", "isDone": true }), tasks["data"]["tasks"][3]);
}

/// The page shows these messages, so they must be for people.
#[tokio::test]
async fn refused_changes_say_why() {
    let router = server::router(create_cortenql().await.unwrap());
    for (name, variables, message) in [
        ("ADD_TASK", json!({ "title": " " }), "A task needs a title."),
        ("UPDATE_TASK", json!({ "id": "0", "title": "", "isDone": false }), "A task needs a title."),
        ("UPDATE_TASK", json!({ "id": "99", "isDone": true }), "There is no such task."),
    ] {
        assert_eq!(message, run(&router, name, variables).await["errors"][0]["message"]);
    }
    assert_eq!("1 of 3 done", run(&router, "TASKS", json!({})).await["data"]["progress"]);
}

/// The browser of somebody who visits a website sends its requests with the name of the website.
#[tokio::test]
async fn other_hosts_are_refused() {
    let router = server::router(create_cortenql().await.unwrap());
    for (host, status) in [("127.0.0.1:8080", StatusCode::OK), ("evil.example:8080", StatusCode::FORBIDDEN)] {
        let request = Request::get("/graphiql").header("host", host).body(Body::empty()).unwrap();
        assert_eq!(status, router.clone().oneshot(request).await.unwrap().status(), "{host}");
    }
}
