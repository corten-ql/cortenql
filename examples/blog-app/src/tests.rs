//! HTTP requests to the router, each test with a database of its own in memory.
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

struct App {
    router: Router,
    database: Arc<SqlitePool>,
    statements: Arc<AtomicUsize>,
}
impl App {
    async fn new() -> Self {
        let statements = Arc::new(AtomicUsize::new(0));
        let count = statements.clone();
        // The pool lends its connection for each statement, and calls this before.
        let pool = SqlitePoolOptions::new().before_acquire(move |_, _| {
            count.fetch_add(1, Ordering::Relaxed);
            Box::pin(async { Ok(true) })
        });
        let database = Arc::new(database::open("sqlite::memory:", pool).await.unwrap());
        Self { router: server::router(create_cortenql(database.clone()).await.unwrap()), database, statements }
    }
    /// How many SQL statements have run.
    fn statements(&self) -> usize {
        self.statements.load(Ordering::Relaxed)
    }
    /// The response to a request, of this author if there is one.
    async fn send(&self, author_id: Option<&str>, query: &str, variables: Value) -> Value {
        let mut request =
            Request::post("/graphql").header("host", "localhost:8080").header("content-type", "application/json");
        if let Some(id) = author_id {
            request = request.header("x-author-id", id);
        }
        let body = Body::from(json!({ "query": query, "variables": variables }).to_string());
        let response = self.router.clone().oneshot(request.body(body).unwrap()).await.unwrap();
        assert_eq!(StatusCode::OK, response.status());
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
    }
    async fn data(&self, author_id: Option<&str>, query: &str, variables: Value) -> Value {
        let mut response = self.send(author_id, query, variables).await;
        assert!(response.get("errors").is_none(), "{query}: {response}");
        response["data"].take()
    }
    /// The code and the message of the only error.
    async fn error(&self, author_id: Option<&str>, query: &str, variables: Value) -> (String, String) {
        let response = self.send(author_id, query, variables).await;
        let errors = response["errors"].as_array().unwrap_or_else(|| panic!("{query}: {response}"));
        assert_eq!(1, errors.len(), "{errors:?}");
        let text = |value: &Value| value.as_str().unwrap_or_else(|| panic!("{response}")).to_owned();
        (text(&errors[0]["extensions"]["code"]), text(&errors[0]["message"]))
    }
}
fn error(code: &str, message: &str) -> (String, String) {
    (code.into(), message.into())
}

#[tokio::test]
async fn more_posts_do_not_need_more_statements() {
    let app = App::new().await;
    let query = "query ($first: Int) { posts(first: $first) { edges { node {
        byline author { name postCount } comments { edges { node { text author { name } } } }
    } } } }";
    // The posts, their comments, the authors of the posts, those of the comments, and the counts. The five posts have
    // all authors, so those of the comments are there already.
    for (first, statements) in [(2, 5), (5, 4)] {
        let before = app.statements();
        let data = app.data(None, query, json!({ "first": first })).await;
        assert_eq!(first, data["posts"]["edges"].as_array().unwrap().len());
        let expected = json!({
            "byline": "Nanoseconds, by Grace",
            "author": { "name": "Grace", "postCount": 2 },
            "comments": { "edges": [
                { "node": { "text": "May I have one?", "author": { "name": "Ada" } } },
                { "node": { "text": "Elegant.", "author": { "name": "Edsger" } } },
            ] },
        });
        assert_eq!(expected, data["posts"]["edges"][0]["node"]);
        assert_eq!(statements, app.statements() - before, "{first} posts");
    }
}

#[tokio::test]
async fn pages_of_posts() {
    let app = App::new().await;
    let query = "query ($after: String) { posts(first: 2, after: $after) {
        edges { node { title } } pageInfo { hasNextPage hasPreviousPage endCursor }
    } }";
    let mut after = Value::Null;
    for (titles, has_next_page) in [
        (vec!["Nanoseconds", "The first loop"], true),
        (vec!["On go to", "A bug in the relay"], true),
        (vec!["Notes on the engine"], false),
    ] {
        let has_previous_page = !after.is_null();
        let page = app.data(None, query, json!({ "after": after })).await["posts"].take();
        let edges: Vec<_> = titles.iter().map(|title| json!({ "node": { "title": title } })).collect();
        assert_eq!(json!(edges), page["edges"]);
        assert_eq!(has_next_page, page["pageInfo"]["hasNextPage"]);
        assert_eq!(has_previous_page, page["pageInfo"]["hasPreviousPage"]);
        after = page["pageInfo"]["endCursor"].clone();
    }
    let too_many = app.error(None, "{ posts(first: 101) { edges { cursor } } }", json!({})).await;
    assert_eq!(error("BAD_USER_INPUT", "A page has at most 100 items"), too_many);
    let empty = app.error(None, "{ posts(first: 0) { edges { cursor } } }", json!({})).await;
    assert_eq!(error("BAD_USER_INPUT", "A page has at least one item"), empty);
    let wrong = app.error(None, query, json!({ "after": "03" })).await;
    assert_eq!(error("BAD_USER_INPUT", "`after` is not a cursor of this list"), wrong);
}

/// The cursor used to be a position. After a new post, the next page began with the last one of the page before.
#[tokio::test]
async fn a_new_post_does_not_move_the_next_page() {
    let app = App::new().await;
    let query = "query ($after: String) { posts(first: 2, after: $after) {
        edges { node { title } } pageInfo { endCursor }
    } }";
    let first = app.data(None, query, json!({})).await;
    let create = "mutation { createPost(input: { title: \"New\", body: \"Text\" }) { id } }";
    app.data(Some("1"), create, json!({})).await;
    let next = app.data(None, query, json!({ "after": first["posts"]["pageInfo"]["endCursor"] })).await;
    let expected = json!([{ "node": { "title": "On go to" } }, { "node": { "title": "A bug in the relay" } }]);
    assert_eq!(expected, next["posts"]["edges"]);
}

/// A client that keeps objects by their ID would have the author twice.
#[tokio::test]
async fn each_author_has_one_id() {
    let app = App::new().await;
    let query = "query ($id: ID!) { node(id: $id) { id ... on Author { name } } }";
    // `Author:1`, `Author:01` and `Author:%2B1`, which is `+1`.
    let (id, others) = ("QXV0aG9yOjE=", ["QXV0aG9yOjAx", "QXV0aG9yOiUyQjE="]);
    let ada = json!({ "node": { "id": id, "name": "Ada" } });
    assert_eq!(ada, app.data(None, query, json!({ "id": id })).await);
    for other in others {
        let (code, message) = app.error(None, query, json!({ "id": other })).await;
        assert_eq!("NOT_FOUND", code, "{message}");
    }
}

/// The counts and the comments are loaded for all objects together.
#[tokio::test]
async fn a_wrong_id_does_not_fail_the_other_objects() {
    let app = App::new().await;
    let query = "query ($ids: [ID!]!) { nodes(ids: $ids) {
        ... on Author { name postCount } ... on Post { title comments(first: 1) { edges { node { text } } } }
    } }";
    let comments = json!({ "edges": [{ "node": { "text": "Where can I buy it?" } }] });
    // `Author:1` and `Author:01`, then `Post:1` and `Post:01`.
    for (ids, expected, wrong) in [
        (["QXV0aG9yOjE=", "QXV0aG9yOjAx"], json!({ "name": "Ada", "postCount": 2 }), "Author"),
        (["UG9zdDox", "UG9zdDowMQ=="], json!({ "title": "Notes on the engine", "comments": comments }), "Post"),
    ] {
        let response = app.send(None, query, json!({ "ids": ids })).await;
        assert_eq!(json!([expected, null]), response["data"]["nodes"], "{response}");
        for error in response["errors"].as_array().unwrap() {
            assert_eq!(format!("There is no {wrong} with the ID 01"), error["message"]);
            assert_eq!(json!(["nodes", 1]), json!(error["path"].as_array().unwrap()[..2]));
        }
    }
}

#[tokio::test]
async fn pages_of_comments() {
    let app = App::new().await;
    let query = "query ($after: String) { posts(first: 2) { edges { node {
        comments(first: 1, after: $after) { edges { node { text } } pageInfo { hasNextPage endCursor } }
        all: comments { edges { node { text } } }
    } } } }";
    let mut after = Value::Null;
    // The cursor is from the first post. The comment of the second one is newer, so it comes after it too.
    for (comments, has_next_page) in [(["May I have one?", "How often?"], true), (["Elegant.", "How often?"], false)] {
        let before = app.statements();
        let data = app.data(None, query, json!({ "after": after })).await;
        // The posts, this page of their comments, and the page of `all`.
        assert_eq!(3, app.statements() - before);
        let posts = data["posts"]["edges"].as_array().unwrap();
        for (post, comment) in posts.iter().zip(comments) {
            assert_eq!(json!([{ "node": { "text": comment } }]), post["node"]["comments"]["edges"]);
        }
        assert_eq!(2, posts[0]["node"]["all"]["edges"].as_array().unwrap().len());
        let page = &posts[0]["node"]["comments"]["pageInfo"];
        assert_eq!(has_next_page, page["hasNextPage"]);
        after = page["endCursor"].clone();
    }
    // The other pages are still there.
    let query = "{ posts(first: 1) { edges { node {
        comments(first: 101) { edges { cursor } } all: comments { edges { node { text } } }
    } } } }";
    let response = app.send(None, query, json!({})).await;
    assert_eq!("A page has at most 100 items", response["errors"][0]["message"]);
}

#[tokio::test]
async fn only_signed_in_clients_see_emails_and_publish() {
    let app = App::new().await;
    let email = "{ posts(first: 1) { edges { node { author { name email } } } } }";
    let response = app.send(None, email, json!({})).await;
    let author = &response["data"]["posts"]["edges"][0]["node"]["author"];
    assert_eq!(&json!({ "name": "Grace", "email": null }), author);
    let sign_in = error("UNAUTHENTICATED", "Sign in first");
    assert_eq!(sign_in, app.error(None, email, json!({})).await);
    let data = app.data(Some("1"), email, json!({})).await;
    assert_eq!("grace@example.com", data["posts"]["edges"][0]["node"]["author"]["email"]);

    let create = "mutation ($title: String!) {
        createPost(input: { title: $title, body: \"Text\" }) { id byline author { postCount } }
    }";
    let before = app.statements();
    assert_eq!(sign_in, app.error(None, create, json!({ "title": "Mine" })).await);
    assert_eq!(before, app.statements());
    let empty = app.error(Some("3"), create, json!({ "title": " " })).await;
    assert_eq!(error("BAD_USER_INPUT", "The title must not be empty"), empty);
    let created = app.data(Some("3"), create, json!({ "title": "Mine" })).await["createPost"].take();
    assert_eq!("Mine, by Edsger", created["byline"]);
    assert_eq!(2, created["author"]["postCount"]);

    // The ID that clients got finds the post again, with its new comment.
    let comment = "mutation ($id: ID!) { addComment(input: { postId: $id, text: \"First!\" }) { author { name } } }";
    let id = json!({ "id": created["id"] });
    assert_eq!("Ada", app.data(Some("1"), comment, id.clone()).await["addComment"]["author"]["name"]);
    let node = "query ($id: ID!) { node(id: $id) { id ... on Post { title comments { edges { node { text } } } } } }";
    let expected =
        json!({ "id": created["id"], "title": "Mine", "comments": { "edges": [{ "node": { "text": "First!" } }] } });
    assert_eq!(expected, app.data(None, node, id).await["node"]);
}

/// The browser of somebody who visits a website sends its requests with the name of the website.
#[tokio::test]
async fn other_hosts_are_refused() {
    let router = App::new().await.router;
    for (host, status) in [
        ("localhost:8080", StatusCode::OK),
        ("127.0.0.1:8080", StatusCode::OK),
        ("evil.example:8080", StatusCode::FORBIDDEN),
        ("localhost.evil.example", StatusCode::FORBIDDEN),
    ] {
        let request = Request::get("/graphiql").header("host", host).body(Body::empty()).unwrap();
        assert_eq!(status, router.clone().oneshot(request).await.unwrap().status(), "{host}");
    }
}

#[tokio::test]
async fn errors_do_not_tell_clients_about_the_database() {
    let app = App::new().await;
    // The statement fails without its table.
    sqlx::query("DROP TABLE comments").execute(&*app.database).await.unwrap();
    let comments = "{ posts(first: 1) { edges { node { comments { edges { cursor } } } } } }";
    assert_eq!(error("INTERNAL", "Something went wrong"), app.error(None, comments, json!({})).await);
}

#[tokio::test]
async fn the_viewer_is_the_author_who_sent_the_request() {
    let app = App::new().await;
    let viewer = "{ viewer { name email postCount } }";
    assert_eq!(json!({ "viewer": null }), app.data(None, viewer, json!({})).await);
    let ada = json!({ "viewer": { "name": "Ada", "email": "ada@example.com", "postCount": 2 } });
    assert_eq!(ada, app.data(Some("1"), viewer, json!({})).await);

    // The posts module asks for the viewer, so it learns that there is no such author.
    let create = "mutation { createPost(input: { title: \"T\", body: \"B\" }) { id } }";
    let unknown = app.error(Some("99"), create, json!({})).await;
    assert_eq!(error("NOT_FOUND", "There is no Author with the ID 99"), unknown);
}
