//! Lists that are answered in one step. Each query also runs the usual way, one object at a time, and must give the same.
use std::sync::{Arc, Mutex};

use cortenql_errors::error::Error;
use futures_util::future::FutureExt;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, errors, Setup, TestChecker, TestNodeResolver, TestResolver};
use super::{map, object_type, plain_schema};
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::field_resolver_executor::FieldSelector;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::execution::probe::Step;

const SDL: &str = "type Query { posts: [Post] pages: [[Post!]] titles: Int tags: [Tag] }
    interface Node { id: ID! }
    type Post implements Node { id: ID! title: String! tags: [Tag] likes: Int! shout(mark: String): String }
    type Tag { text: String color: String uses: Int }";

/// The IDs of each call of the node resolver, and the name of each other resolver with what it was called for.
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
    // Each gives a value for what it requires of the object, and fails for some.
    let of_object = |name: &'static str, required: &'static str| {
        let seen = calls.clone();
        TestResolver::batching(move |selectors| {
            let value = |selector: &Arc<FieldSelector>| {
                let object = (selector.sync_object_value_getter)().now_or_never().unwrap().unwrap();
                object.get(required).unwrap().to_json().unwrap().as_str().unwrap().to_owned()
            };
            let values = selectors.iter().map(value).collect::<Vec<_>>();
            seen.lock().unwrap().push([vec![name.to_owned()], values.clone()].concat());
            let result = |(selector, value): (&Arc<FieldSelector>, &String)| match (name, value.as_str()) {
                ("likes", "4") | ("uses", "graphql") => Err(error("it broke")),
                ("shout", _) => Ok(json!(format!("{value}{}", selector.arguments["mark"].as_str().unwrap())).into()),
                _ => Ok(json!(value.len()).into()),
            };
            selectors.iter().zip(&values).map(result).collect()
        })
    };
    let tags = TestResolver::new(|_, _| async {
        let tag = |text: &str| {
            let mut tag = ResolvedEngineObjectData::builder(object_type(&plain_schema(SDL), "Tag"));
            tag.put("text", json!(text));
            EngineValue::from(tag.build() as Arc<dyn EngineObjectData>)
        };
        Ok(vec![tag("rust"), EngineValue::Null, tag("graphql")].into())
    });
    let titles = TestResolver::new(|selector, _| async move {
        (selector.sync_query_value_getter)().await?;
        Ok(json!(2).into())
    });
    let mut setup = Setup::new(SDL)
        .resolver("Query.posts", references(&[&["1", "2"]], true))
        .resolver("Query.pages", references(&[&["1"], &[], &["2", "4"]], false))
        .resolver("Query.titles", titles.on_query("posts { title likes }"))
        .resolver("Query.tags", tags)
        .resolver("Post.likes", of_object("likes", "id").on_object("Post", "id"))
        .resolver("Post.shout", of_object("shout", "title").on_object("Post", "title"))
        .resolver("Tag.uses", of_object("uses", "text").on_object("Tag", "text"))
        .node_resolver(posts);
    setup.probe.every_field_has_a_result = !in_one_step;
    let fields: Arc<Mutex<Vec<String>>> = Arc::default();
    let executed = fields.clone();
    let setup = setup.on_step(move |step, parameters| {
        if step == Step::ExecuteField {
            executed.lock().unwrap().push(parameters.step_info.path.to_string());
        }
        Ok(())
    });
    (setup, calls, fields)
}

/// Runs the query both ways, and compares the answers and the calls of resolvers. Gives the data and the errors.
async fn run(post: Post, query: &str) -> (JsonValue, Vec<String>) {
    let mut results = Vec::new();
    for in_one_step in [false, true] {
        let (setup, calls, _) = setup(post, in_one_step);
        let result = setup.run(query).await;
        let mut calls = std::mem::take(&mut *calls.lock().unwrap());
        // In a batch, the usual way goes from object to object, and one step goes from field to field.
        calls.iter_mut().for_each(|call| call.sort());
        calls.sort();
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
    assert_eq!((json!({"pages": [[title("1")], [], [title("2"), title("4")]]}), 0), (pages, errors.len()));
}

#[tokio::test]
async fn a_resolver_of_a_field_is_called_once_for_the_list() {
    let (setup, calls, fields) = setup(post, true);
    let expected = |id: &str| json!({"likes": 1, "a": format!("Post {id}!"), "b": format!("Post {id}?"), "id": id});
    let query = "{ posts { likes a: shout(mark: \"!\") b: shout(mark: \"?\") id } }";
    assert_eq!(json!({"posts": [expected("1"), expected("2")]}), setup.data(query).await);
    assert_eq!(["/posts"], fields.lock().unwrap()[..]);
    let mut calls = calls.lock().unwrap().clone();
    calls.sort();
    // Both arguments of `shout` are in one call.
    let shout = vec!["shout", "Post 1", "Post 2", "Post 1", "Post 2"];
    assert_eq!(vec![vec!["1", "2"], vec!["likes", "1", "2"], shout], calls);
    assert_eq!(0, run(post, query).await.1.len());
}

#[tokio::test]
async fn objects_in_memory_are_answered_in_one_step_too() {
    let (tags, errors) = run(post, "{ tags { text uses } }").await;
    // The failure of one object is not that of the others.
    assert_eq!(json!([{"text": "rust", "uses": 4}, null, {"text": "graphql", "uses": null}]), tags["tags"]);
    assert!(errors.len() == 1 && errors[0].starts_with("/tags[2]/uses: "), "{errors:?}");
}

#[tokio::test]
async fn failures_are_reported_and_no_resolver_is_called_again() {
    let (posts, errors) = run(second_post_fails, QUERY).await;
    assert!(posts["posts"][0].is_object() && posts["posts"][1].is_null(), "{posts}");
    assert!(errors.len() == 1 && errors[0].starts_with("/posts[1]: "), "{errors:?}");

    // `title` is not allowed to be null, so the post is.
    let (posts, errors) = run(|id| Ok(json!({"id": id, "title": null})), "{ posts { title } }").await;
    assert_eq!((json!([null, null]), 2), (posts["posts"].clone(), errors.len()));
    let (pages, _) = run(second_post_fails, "{ pages { id } }").await;
    assert_eq!(json!([[{"id": "1"}], [], null]), pages["pages"]);

    // `likes` fails for the last one. The others have been loaded, whatever is read of them.
    let (pages, errors) = run(post, "{ pages { likes shout(mark: \"!\") } }").await;
    assert_eq!(json!([[{"likes": 1, "shout": "Post 1!"}], [], null]), pages["pages"]);
    assert!(errors.len() == 1 && errors[0].starts_with("/pages[2][1]/likes: "), "{errors:?}");
    let (_, errors) = run(second_post_fails, "{ posts { likes shout(mark: \"!\") } }").await;
    assert_eq!(1, errors.len());

    // The loader forgets a call that fails as a whole, but the list does not.
    let (posts, errors) = run(|_| panic!("the database is gone"), "{ posts { title } }").await;
    assert_eq!((json!([null, null]), 2), (posts["posts"].clone(), errors.len()));
}

#[tokio::test]
async fn access_checks_are_not_skipped() {
    let denied = || TestChecker::denying("not for you");
    let checks: [(&str, &str, fn(Setup, TestChecker) -> Setup); 6] = [
        ("{ posts { id } }", "/posts[0]: ", |setup, check| setup.type_checker("Post", check)),
        ("{ posts { id title } }", "/posts[0]/title: ", |setup, check| setup.field_checker("Post.title", check)),
        ("{ posts { likes } }", "/posts[0]/likes: ", |setup, check| setup.field_checker("Post.likes", check)),
        ("{ posts { tags { uses } } }", "/posts[0]/tags[0]/uses: ", |setup, check| {
            setup.field_checker("Tag.uses", check)
        }),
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
    for query in [
        "{ posts { id likes } titles }",
        "{ titles posts { likes title } }",
        "{ a: posts { likes } posts { likes title } titles }",
        "{ titles posts { tags { text } } }",
        "{ a: posts { id } posts { title } }",
    ] {
        assert_eq!(0, run(post, query).await.1.len());
    }
}

#[tokio::test]
async fn a_request_with_a_list_is_freed_when_it_is_done() {
    for (post, query) in
        [(post as Post, QUERY), (second_post_fails, QUERY), (post, "{ posts { likes } pages { likes } }")]
    {
        let (setup, ..) = setup(post, true);
        setup.run(query).await;
        let request = Arc::downgrade(&setup.last_request.lock().unwrap().take().unwrap());
        assert_eq!(0, request.strong_count());
    }
}
