//! Objects below a list that is answered in one step, such as the authors of posts. Each query also runs the usual way, one object at a time, and must give the same.
use std::sync::{Arc, Mutex};

use cortenql_errors::error::Error;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{data, error, errors, Setup, TestNodeResolver, TestResolver};
use super::{object_type, plain_schema};
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::execution::probe::Step;

const SDL: &str = "type Query { posts: [Post] authors: Int }
    interface Node { id: ID! }
    type Post implements Node { id: ID! title: String! likes: Int! author: User tags: [Tag] }
    type User implements Node { id: ID! name: String friends: [User] }
    type Tag { text: String color: String }";

/// The resolver, and how many objects it was called with.
type Calls = Arc<Mutex<Vec<(&'static str, usize)>>>;

/// What the resolvers give for each object that they are called with, in their order.
#[derive(Clone, Copy)]
struct Blog {
    posts: fn(&str) -> Result<JsonValue, Error>,
    users: fn(&str) -> Result<JsonValue, Error>,
    likes: fn(usize) -> Result<JsonValue, Error>,
}
const BLOG: Blog = Blog {
    posts: |id| Ok(json!({"id": id, "title": format!("Post {id}")})),
    users: |id| Ok(json!({"id": id, "name": format!("User {id}")})),
    likes: |index| Ok(json!(index)),
};

fn object(type_name: &str, fields: JsonValue) -> Arc<dyn EngineObjectData> {
    let mut object = ResolvedEngineObjectData::builder(object_type(&plain_schema(SDL), type_name));
    let JsonValue::Object(fields) = fields else { panic!("not an object") };
    for (name, value) in fields {
        object.put(name, value);
    }
    object.build()
}

impl Blog {
    /// The blog, with two posts by two users who are friends.
    fn setup(self, in_one_step: bool) -> (Setup, Calls, Arc<Mutex<Vec<String>>>) {
        let calls = Calls::default();
        let log = |name: &'static str| {
            let calls = calls.clone();
            move |count: usize| calls.lock().unwrap().push((name, count))
        };
        let nodes = |type_name: &'static str, fields: fn(&str) -> Result<JsonValue, Error>| {
            let log = log(type_name);
            TestNodeResolver::batching(type_name, move |selectors| {
                log(selectors.len());
                selectors.iter().map(|selector| Ok(object(type_name, fields(&selector.id)?))).collect()
            })
        };
        // Batching resolvers do not get a context, so these references are made before.
        let references: Arc<Mutex<Vec<EngineValue>>> = Arc::default();
        let made = references.clone();
        let posts = TestResolver::new(move |_, context| {
            let reference = |type_name: &str, id: &str| {
                let object_type = object_type(context.full_schema(), type_name);
                EngineValue::NodeReference(context.create_node_reference(id, &object_type))
            };
            *made.lock().unwrap() = vec![reference("User", "a"), reference("User", "b")];
            let posts = vec![reference("Post", "1"), reference("Post", "2")];
            async move { Ok(posts.into()) }
        });
        let (authors, friends) = (references.clone(), references);
        let (log_author, log_friends, log_likes, log_tags) = (log("author"), log("friends"), log("likes"), log("tags"));
        let author = TestResolver::batching(move |selectors| {
            log_author(selectors.len());
            authors.lock().unwrap().iter().cloned().map(Ok).collect()
        });
        let friends = TestResolver::batching(move |selectors| {
            log_friends(selectors.len());
            selectors.iter().map(|_| Ok(friends.lock().unwrap().clone().into())).collect()
        });
        let likes = TestResolver::batching(move |selectors| {
            log_likes(selectors.len());
            (0..selectors.len()).map(|index| Ok((self.likes)(index)?.into())).collect()
        });
        let tags = TestResolver::batching(move |selectors| {
            log_tags(selectors.len());
            let tag = |text: &str| EngineValue::from(object("Tag", json!({"text": text, "color": null})));
            selectors.iter().map(|_| Ok(vec![tag("rust"), tag("graphql")].into())).collect()
        });

        let mut setup = Setup::new(SDL)
            .resolver("Query.posts", posts)
            .resolver(
                "Query.authors",
                TestResolver::new(|selector, _| async move {
                    (selector.sync_query_value_getter)().await?;
                    Ok(json!(2).into())
                })
                .on_query("posts { likes author { name friends { name } } }"),
            )
            .resolver("Post.author", author.on_object("Post", "title"))
            .resolver("Post.likes", likes.on_object("Post", "id"))
            .resolver("Post.tags", tags)
            .resolver("User.friends", friends)
            .node_resolver(nodes("Post", self.posts))
            .node_resolver(nodes("User", self.users));
        setup.probe.every_field_has_a_result = !in_one_step;
        // Below a list that is answered in one step, no field is executed on its own.
        let fields: Arc<Mutex<Vec<String>>> = Arc::default();
        let seen = fields.clone();
        let setup = setup.on_step(move |step, parameters| {
            if step == Step::ExecuteField {
                seen.lock().unwrap().push(parameters.step_info.path.to_string());
            }
            Ok(())
        });
        (setup, calls, fields)
    }

    /// Runs the query both ways, and compares the answers and the calls of resolvers. Gives the data and the errors.
    async fn run(self, query: &str) -> (JsonValue, Vec<String>) {
        let mut results = Vec::new();
        for in_one_step in [false, true] {
            let (setup, calls, _) = self.setup(in_one_step);
            let result = setup.run(query).await;
            let mut calls = std::mem::take(&mut *calls.lock().unwrap());
            calls.sort();
            results.push((data(&result), errors(&result), calls));
        }
        let [usual, in_one_step] = <[_; 2]>::try_from(results).unwrap();
        assert_eq!(usual, in_one_step, "{query}");
        (usual.0, usual.1)
    }
}

const QUERY: &str = "{ posts { __typename id name: title likes author { name friends { id name } } tags { text } } }";

#[tokio::test]
async fn everything_below_a_list_is_loaded_in_one_step() {
    let (setup, calls, fields) = BLOG.setup(true);
    let friends = json!([{"id": "a", "name": "User a"}, {"id": "b", "name": "User b"}]);
    let post = |id: &str, likes: usize, author: &str| {
        json!({
            "__typename": "Post", "id": id, "name": format!("Post {id}"), "likes": likes,
            "author": {"name": format!("User {author}"), "friends": friends},
            "tags": [{"text": "rust"}, {"text": "graphql"}],
        })
    };
    assert_eq!(json!({"posts": [post("1", 0, "a"), post("2", 1, "b")]}), setup.data(QUERY).await);
    assert_eq!(["/posts"], fields.lock().unwrap()[..]);
    let mut calls = calls.lock().unwrap().clone();
    calls.sort();
    assert_eq!([("Post", 2), ("User", 2), ("author", 2), ("friends", 2), ("likes", 2), ("tags", 2)], calls[..]);
}

#[tokio::test]
async fn failures_are_reported_and_no_resolver_is_called_again() {
    assert_eq!(0, BLOG.run(QUERY).await.1.len());
    let fails = |id: &str| match id {
        "2" | "b" => Err(error("it broke")),
        _ => Ok(json!({"id": id, "title": "title", "name": "name"})),
    };
    let (posts, errors) = Blog { posts: fails, ..BLOG }.run(QUERY).await;
    assert!(posts["posts"][0]["author"].is_object() && posts["posts"][1].is_null(), "{posts}");
    assert!(errors.len() == 1 && errors[0].starts_with("/posts[1]: "), "{errors:?}");

    let (posts, errors) = Blog { users: fails, ..BLOG }.run(QUERY).await;
    assert!(posts["posts"][1]["author"].is_null() && posts["posts"][0]["author"]["friends"][1].is_null(), "{posts}");
    assert_eq!(2, errors.len());

    // `likes` is not allowed to be null, so the post is.
    for likes in [|_| Ok(json!(null)), |index| if index == 0 { Err(error("it broke")) } else { Ok(json!(1)) }] {
        let (posts, errors) = Blog { likes, ..BLOG }.run(QUERY).await;
        assert!(posts["posts"][0].is_null() && errors[0].starts_with("/posts[0]/likes: "), "{posts} {errors:?}");
    }
    let without_title = |id: &str| Ok(json!({"id": id}));
    assert_eq!(
        json!([null, null]),
        Blog { posts: without_title, ..BLOG }.run("{ posts { title tags { text } } }").await.0["posts"]
    );
}

#[tokio::test]
async fn others_that_read_the_list_get_what_was_loaded() {
    for query in [
        "{ posts { likes author { name friends { name } } } authors }",
        "{ authors posts { likes author { friends { id } } } }",
    ] {
        let (answer, errors) = BLOG.run(query).await;
        assert_eq!((&json!(2), 0), (&answer["authors"], errors.len()));
    }
}

#[tokio::test]
async fn a_request_with_objects_below_a_list_is_freed_when_it_is_done() {
    let fails = |id: &str| if id == "b" { Err(error("it broke")) } else { Ok(json!({"id": id, "name": "name"})) };
    for blog in [BLOG, Blog { users: fails, ..BLOG }] {
        let (setup, ..) = blog.setup(true);
        setup.run(QUERY).await;
        let request = Arc::downgrade(&setup.last_request.lock().unwrap().take().unwrap());
        assert_eq!(0, request.strong_count());
    }
}
