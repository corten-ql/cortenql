//! Lists that are answered in one step. Each query also runs the usual way, one object at a time, and must give the same.
use std::sync::{Arc, Mutex};

use cortenql_errors::error::Error;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, errors, Setup, TestChecker, TestNodeResolver, TestResolver};
use super::{map, object_type, plain_schema};
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::execution::probe::Step;

const SDL: &str = "type Query { posts: [Post] pages: [[Post!]] titles: Int }
    interface Node { id: ID! }
    type Post implements Node { id: ID! title: String! tags: [Tag] }
    type Tag { text: String color: String }";

/// The IDs of each call of the node resolver.
type Calls = Arc<Mutex<Vec<Vec<String>>>>;
/// What the node resolver gives for an ID.
type Post = fn(&str) -> Result<JsonValue, Error>;

fn post(id: &str) -> Result<JsonValue, Error> {
    Ok(json!({"id": id, "title": format!("Post {id}")}))
}
fn second_post_fails(id: &str) -> Result<JsonValue, Error> {
    if id == "2" {
        Err(error("it broke"))
    } else {
        post(id)
    }
}

/// Posts 1 and 2, in a list and in pages. Also gives the calls, and the paths of the fields that were executed one by
/// one.
fn setup(post: Post, in_one_step: bool) -> (Setup, Calls, Arc<Mutex<Vec<String>>>) {
    let calls = Calls::default();
    let seen = calls.clone();
    let posts = TestNodeResolver::batching("Post", move |selectors| {
        seen.lock().unwrap().push(selectors.iter().map(|selector| selector.id.clone()).collect());
        let builder = |type_name| ResolvedEngineObjectData::builder(object_type(&plain_schema(SDL), type_name));
        let to_object = |fields: JsonValue| {
            let mut tag = builder("Tag");
            tag.put("text", json!("rust"));
            let mut object = builder("Post");
            object.put("tags", vec![EngineValue::from(tag.build() as Arc<dyn EngineObjectData>), EngineValue::Null]);
            for (name, value) in map(fields) {
                object.put(name, value);
            }
            object.build() as _
        };
        selectors.iter().map(|selector| post(&selector.id).map(to_object)).collect()
    });
    let references = |ids: &'static [&'static [&'static str]], is_flat: bool| {
        TestResolver::new(move |_, context| {
            let post = object_type(context.full_schema(), "Post");
            let reference = |id: &&str| EngineValue::NodeReference(context.create_node_reference(id, &post));
            let mut pages = ids.iter().map(|page| page.iter().map(reference).collect::<Vec<_>>().into());
            let list: EngineValue = if is_flat { pages.next().unwrap() } else { pages.collect::<Vec<_>>().into() };
            async move { Ok(list) }
        })
    };
    let titles = TestResolver::new(|selector, _| async move {
        (selector.sync_query_value_getter)().await?;
        Ok(json!(2).into())
    });
    let mut setup = Setup::new(SDL)
        .resolver("Query.posts", references(&[&["1", "2"]], true))
        .resolver("Query.pages", references(&[&["1"], &[], &["2", "3"]], false))
        .resolver("Query.titles", titles.on_query("posts { title }"))
        .node_resolver(posts);
    setup.probe.every_field_has_a_result = !in_one_step;
    let fields: Arc<Mutex<Vec<String>>> = Arc::default();
    let executed = fields.clone();
    let setup = setup.on_step(move |step, parameters| {
        if step == Step::ExecuteField {
            executed.lock().unwrap().push(parameters.path().to_string());
        }
        Ok(())
    });
    (setup, calls, fields)
}

/// Runs the query both ways, and compares the answers and the calls of the node resolver. Gives the data and the errors.
async fn run(post: Post, query: &str) -> (JsonValue, Vec<String>) {
    let mut results = Vec::new();
    for in_one_step in [false, true] {
        let (setup, calls, _) = setup(post, in_one_step);
        let result = setup.run(query).await;
        let calls = std::mem::take(&mut *calls.lock().unwrap());
        results.push((data(&result), errors(&result), calls));
    }
    let [usual, in_one_step] = <[_; 2]>::try_from(results).unwrap();
    assert_eq!(usual, in_one_step, "{query}");
    (usual.0, usual.1)
}

const QUERY: &str = "{ posts { __typename id name: title tags { text } } }";

#[tokio::test]
async fn a_list_of_nodes_is_answered_in_one_step() {
    let (setup, calls, fields) = setup(post, true);
    let expected = |id: &str| {
        let tags = json!([{"text": "rust"}, null]);
        json!({"__typename": "Post", "id": id, "name": format!("Post {id}"), "tags": tags})
    };
    assert_eq!(json!({"posts": [expected("1"), expected("2")]}), setup.data(QUERY).await);
    assert_eq!(["/posts"], fields.lock().unwrap()[..], "no field of a post is executed on its own");
    assert_eq!(vec![vec!["1", "2"]], *calls.lock().unwrap());
    assert_eq!(0, run(post, QUERY).await.1.len());

    let (pages, errors) = run(post, "{ pages { title } }").await;
    let title = |id: &str| json!({"title": format!("Post {id}")});
    assert_eq!((json!({"pages": [[title("1")], [], [title("2"), title("3")]]}), 0), (pages, errors.len()));
}

#[tokio::test]
async fn failures_are_reported_and_no_node_is_loaded_again() {
    let (posts, errors) = run(second_post_fails, QUERY).await;
    assert!(posts["posts"][0].is_object() && posts["posts"][1].is_null(), "{posts}");
    assert!(errors.len() == 1 && errors[0].starts_with("/posts[1]: "), "{errors:?}");

    // `title` is not allowed to be null, so the post is.
    let (posts, errors) = run(|id| Ok(json!({"id": id, "title": null})), "{ posts { title } }").await;
    assert_eq!((json!([null, null]), 2), (posts["posts"].clone(), errors.len()));
    let (pages, _) = run(second_post_fails, "{ pages { id } }").await;
    assert_eq!(json!([[{"id": "1"}], [], null]), pages["pages"]);

    // The loader forgets a call that fails as a whole, but the list does not.
    let (posts, errors) = run(|_| panic!("the database is gone"), "{ posts { title } }").await;
    assert_eq!((json!([null, null]), 2), (posts["posts"].clone(), errors.len()));
}

#[tokio::test]
async fn access_checks_are_not_skipped() {
    let denied = || TestChecker::denying("not for you");
    let checks: [(&str, &str, fn(Setup, TestChecker) -> Setup); 4] = [
        ("{ posts { id } }", "/posts[0]: ", |setup, check| setup.type_checker("Post", check)),
        ("{ posts { id title } }", "/posts[0]/title: ", |setup, check| setup.field_checker("Post.title", check)),
        ("{ posts { tags { text } } }", "/posts[0]/tags[0]: ", |setup, check| setup.type_checker("Tag", check)),
        ("{ posts { tags { text } } }", "/posts[0]/tags[0]/text: ", |setup, check| {
            setup.field_checker("Tag.text", check)
        }),
    ];
    for (query, path, add) in checks {
        let result = add(setup(post, true).0, denied()).run(query).await;
        let errors = errors(&result);
        assert!(errors.len() == 2 && errors[0].starts_with(path), "{query}: {errors:?}");
        assert!(!data(&result).to_string().contains("Post 1"), "{query}");
    }
}

#[tokio::test]
async fn others_that_read_the_list_get_what_was_loaded() {
    for query in
        ["{ posts { id title } titles }", "{ titles posts { tags { text } } }", "{ a: posts { id } posts { title } }"]
    {
        assert_eq!(0, run(post, query).await.1.len());
    }
}

#[tokio::test]
async fn a_request_with_a_list_is_freed_when_it_is_done() {
    for post in [post, second_post_fails] {
        let (setup, ..) = setup(post, true);
        setup.run(QUERY).await;
        let request = Arc::downgrade(&setup.last_request.lock().unwrap().take().unwrap());
        assert_eq!(0, request.strong_count());
    }
}
