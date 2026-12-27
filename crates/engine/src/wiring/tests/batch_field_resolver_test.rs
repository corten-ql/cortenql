//! Kotlin: `BatchFieldResolverContract`, `FieldDataLoaderContract`.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::future::join_all;
use serde_json::{json, Value};
use tokio::sync::Notify;

use crate::api::engine_value::EngineValue;
use crate::api::field_resolver_executor::FieldSelector;
use crate::api::selection_set_variable::SelectionSetVariable;

use super::harness::*;

/// `Query.items` gives items whose `x` counts up from one.
fn items(y: Resolver) -> Runner {
    let items = Resolver::new(|call| async move {
        let items = (1..=call.args.int("size")?).map(|x| call.new_object("Item", json!({"x": x})));
        Ok(items.collect::<Vec<_>>())
    });
    module("extend type Query { items(size: Int = 2): [Item!]! } type Item { x: Int y: Int }")
        .field("Query.items", items)
        .field("Item.y", y)
        .engine()
}

#[tokio::test]
async fn items_of_a_batch_read_their_own_objects() {
    let y = Resolver::batch(|selectors, _| async move {
        let objects = join_all(selectors.iter().map(|selector| (selector.sync_object_value_getter)())).await;
        let values = objects.into_iter().map(|object| Ok(json!(object?.int("x")? + 1).into()));
        Ok(selectors.into_iter().zip(values).collect())
    });
    let runner = items(y.object(required("Item", "x")));
    runner.assert_data("{ items(size: 1) { x y } }", json!({"items": [{"x": 1, "y": 2}]})).await;
    runner.assert_data("{ items { x y } }", json!({"items": [{"x": 1, "y": 2}, {"x": 2, "y": 3}]})).await;
}

#[tokio::test]
async fn items_of_a_list_are_one_batch() {
    let y = Resolver::batch(|selectors, _| async move {
        let size = selectors.len();
        each(selectors, |_| Ok(json!(size).into()))
    });
    items(y).assert_data("{ items { x y } }", json!({"items": [{"x": 1, "y": 2}, {"x": 2, "y": 2}]})).await;
}

/// A list can have thousands of objects, and a request can have megabytes of arguments.
#[tokio::test]
async fn the_items_of_a_batch_share_their_arguments() {
    let comments = Resolver::batch(|selectors, _| async move {
        let arguments: Vec<_> = selectors.iter().map(|selector| selector.arguments.clone()).collect();
        let shared = |selector: &Arc<FieldSelector>| {
            arguments.iter().filter(|other| Arc::ptr_eq(other, &selector.arguments)).count()
        };
        each(selectors, |selector| Ok(json!(shared(selector)).into()))
    });
    let posts = |call: Call| async move { Ok(vec![call.new_object("Post", json!({})); 3]) };
    let engine = module("extend type Query { posts: [Post] } type Post { comments(ids: [Int]): Int }")
        .field("Query.posts", Resolver::new(posts))
        .field("Post.comments", comments)
        .engine();
    let query = "query($id: Int) { posts { comments(ids: [$id, $id]) other: comments(ids: [1]) } }";
    let result = engine.run_with(query, json!({"id": 3})).await;
    let post = json!({"comments": 3, "other": 3});
    assert_eq!(json!({"posts": [post, post, post]}), data(&result));
}

#[tokio::test]
async fn the_items_of_a_batch_share_what_follows_from_their_arguments() {
    let shares = Arc::new(Mutex::new(0));
    let seen = shares.clone();
    let count = Resolver::batch(move |selectors, _| {
        let first = &selectors[0].arguments;
        *seen.lock().unwrap() = selectors.iter().filter(|it| Arc::ptr_eq(first, &it.arguments)).count();
        async move { each(selectors, |it| Ok(json!(it.arguments["of"].as_array().unwrap().len()).into())) }
    });
    let comments = Resolver::new(|call| async move { call.object.json("count") });
    let variable = SelectionSetVariable::from_argument("ids", "ids");
    let comments = comments.selecting("Post", "count(of: $ids)", "", &[variable]).unwrap();
    let posts = |call: Call| async move { Ok(vec![call.new_object("Post", json!({})); 3]) };
    let engine =
        module("extend type Query { posts: [Post] } type Post { comments(ids: [Int]): Int count(of: [Int]): Int }")
            .field("Query.posts", Resolver::new(posts))
            .field("Post.comments", comments)
            .field("Post.count", count)
            .engine();
    let post = json!({"comments": 2});
    engine.assert_data("{ posts { comments(ids: [1, 2]) } }", json!({"posts": [post, post, post]})).await;
    assert_eq!(3, *shares.lock().unwrap());
}

#[tokio::test]
async fn a_failing_batch_fails_all_its_items() {
    let runner = items(Resolver::batch(|_, _| async { Err(failure("Item y resolver failed")) }));
    let result = runner.run("{ items { x y } }").await;
    assert_eq!(json!({"items": [{"x": 1, "y": null}, {"x": 2, "y": null}]}), data(&result));
    assert_eq!(vec!["/items[0]/y", "/items[1]/y"], error_paths(&result));
    for error in &result.errors {
        assert!(error.message.contains("Item y resolver failed"));
        assert_eq!("DataFetchingException", error.error_type.as_str());
    }
}

#[tokio::test]
async fn an_item_of_a_batch_can_fail_alone() {
    let y = Resolver::batch(|selectors, _| async move {
        let mut results = Vec::new();
        for selector in selectors {
            let x = (selector.sync_object_value_getter)().await?.int("x")?;
            let even = || failure(format!("Even idx for item: {x}"));
            results.push((selector, if x % 2 == 0 { Err(even()) } else { Ok(json!(x).into()) }));
        }
        Ok(results.into_iter().collect())
    });
    let result = items(y.object(required("Item", "x"))).run("{ items { x y } }").await;
    assert_eq!(json!({"items": [{"x": 1, "y": 1}, {"x": 2, "y": null}]}), data(&result));
    assert_eq!(vec!["/items[1]/y"], error_paths(&result));
    assert!(result.errors[0].message.contains("Even idx for item"));
    assert_eq!("DataFetchingException", result.errors[0].error_type.as_str());
}

#[tokio::test]
async fn a_batch_does_not_have_the_fragments_and_variables_of_one_item() {
    let scopes = Arc::new(Mutex::new(Vec::new()));
    let seen = scopes.clone();
    let y = Resolver::batch(move |selectors, context| {
        let scope = context.field_scope();
        seen.lock().unwrap().push((scope.fragments.len(), scope.variables.len(), selectors.len()));
        async move { each(selectors, |_| Ok(Value::Null.into())) }
    });
    let query = "query($size: Int!) { items(size: $size) { ...Fields } } fragment Fields on Item { x y }";
    let result = items(y).run_with(query, json!({"size": 3})).await;
    assert_eq!(Vec::<String>::new(), errors(&result));
    assert_eq!(vec![(0, 0, 3)], *scopes.lock().unwrap());
}

/// Gives `role` for a batch of users, whose names it needs.
fn roles() -> Resolver {
    Resolver::batch(|selectors, _| async move {
        let mut roles = Vec::new();
        for selector in selectors {
            let name = (selector.sync_object_value_getter)().await?.text("name")?;
            roles.push((selector, Ok(json!(format!("role of {name}")).into())));
        }
        Ok(roles.into_iter().collect())
    })
    .object(required("User", "name"))
}

#[tokio::test]
async fn the_check_of_a_referenced_object_needs_the_same_batch() {
    let engine = module("extend type Query { me: User user: User } type User { name: String role: String }")
        .field("Query.me", Resolver::new(|call| async move { Ok(call.root_field("User", "user", json!({}))) }))
        .object("Query.user", json!({"name": "Ada"}))
        .field("User.role", roles())
        .type_checker("User", Checker::allowing().requiring("user", required("User", "role")))
        .engine();
    engine.assert_data("{ me { role } }", json!({"me": {"role": "role of Ada"}})).await;
}

/// The batch of the operation has `me` and `other`. That of `other` waits for a reference, which needs the role of `me`.
#[tokio::test]
async fn a_reference_needs_the_same_batch_for_another_object() {
    let sdl = "extend type Query { me: User other: User team: Team }
        type User { name: String team: Team role: String } type Team { name: String }";
    let role = Resolver::batch(|selectors, _| async move {
        let mut roles = Vec::new();
        for selector in selectors {
            let user = (selector.sync_object_value_getter)().await?;
            let of_team = if user.get("team")?.is_null() { "" } else { " in a team" };
            roles.push((selector, Ok(json!(format!("role of {}{of_team}", user.text("name")?)).into())));
        }
        Ok(roles.into_iter().collect())
    });
    let team = Resolver::new(|call| async move {
        let name = child(&call.query, "me")?.text("role")?;
        Ok(call.new_object("Team", json!({ "name": name })))
    });
    let team_of = Resolver::new(|call| async move {
        Ok(match call.object.text("name")? == "Ada" {
            true => EngineValue::Null,
            false => call.root_field("Team", "team", json!({})),
        })
    });
    let engine = module(sdl)
        .object("Query.me", json!({"name": "Ada"}))
        .object("Query.other", json!({"name": "Bob"}))
        .field("Query.team", team.query(required("Query", "me { role }")))
        .field("User.team", team_of.object(required("User", "name")))
        .field("User.role", role.object(required("User", "name team { name }")))
        .engine();
    let expected = json!({"me": {"role": "role of Ada"}, "other": {"role": "role of Bob in a team"}});
    engine.assert_data("{ me { role } other { role } }", expected).await;
}

#[tokio::test]
async fn the_resolver_of_a_node_needs_the_same_batch() {
    let sdl = "extend type Query { me: User first: User }
        type User implements Node { id: ID! name: String role: String }";
    let engine = module(sdl)
        .object("Query.first", json!({"name": "Ada"}))
        .field("Query.me", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .node(
            "User",
            NodeResolver::new(|_, context| async move {
                let first = execute_selections(&context, "Query", "first { role }", json!({})).await?;
                let name = child(&first, "first")?.text("role")?;
                Ok(object(context.full_schema(), "User", json!({ "name": name })) as _)
            }),
        )
        .field("User.role", roles())
        .engine();
    engine.assert_data("{ me { role } }", json!({"me": {"role": "role of role of Ada"}})).await;
}

#[tokio::test]
async fn a_batch_that_only_needs_ids_does_not_wait_for_the_nodes() {
    let stock_is_known = Arc::new(Notify::new());
    let has_stock = stock_is_known.clone();
    let sdl = "extend type Query { book: Book } type Book implements Node { id: ID! title: String stock: Int }";
    let stock = Resolver::batch(move |selectors, _| {
        has_stock.notify_one();
        async move { each(selectors, |_| Ok(json!(3).into())) }
    });
    let engine = module(sdl)
        .field("Query.book", Resolver::new(|call| async move { Ok(call.node("Book", "1")) }))
        .node(
            "Book",
            NodeResolver::new(move |_, context| {
                let stock_is_known = stock_is_known.clone();
                async move {
                    stock_is_known.notified().await;
                    Ok(object(context.full_schema(), "Book", json!({"title": "Tides"})) as _)
                }
            }),
        )
        .field("Book.stock", stock.object(required("Book", "id")))
        .engine();
    engine.assert_data("{ book { title stock } }", json!({"book": {"title": "Tides", "stock": 3}})).await;
}

/// The role of one user needs a query, and that needs the role of another user.
#[tokio::test]
async fn an_operation_for_a_batch_needs_the_same_field_of_another_object() {
    let name = Resolver::new(|call| async move {
        let id = call.object.int("id")?;
        if id != 1 {
            return Ok(json!(format!("user {id}")));
        }
        let boss = call.run_query("user(id: 2) { role }", json!({})).await?;
        Ok(json!(child(&boss, "user")?.text("role")?))
    });
    let user = Resolver::new(|call| async move { Ok(call.new_object("User", json!({"id": call.args.int("id")?}))) });
    let engine = module("extend type Query { user(id: Int): User } type User { id: Int name: String role: String }")
        .field("Query.user", user)
        .field("User.name", name.object(required("User", "id")))
        .field("User.role", roles())
        .engine();
    let first = json!({"role": "role of role of user 2"});
    let query = "{ a: user(id: 1) { role } b: user(id: 2) { role } }";
    let answer = tokio::time::timeout(Duration::from_secs(10), engine.run(query)).await;
    assert_eq!(json!({"a": first, "b": {"role": "role of user 2"}}), data(&answer.expect("it waits forever")));
}

#[tokio::test]
async fn a_missing_node_does_not_fail_the_batch_of_the_others() {
    let users = Resolver::new(|call| async move { Ok(["1", "2", "3", "4"].map(|id| call.node("User", id)).to_vec()) });
    let user = NodeResolver::new(|selector, context| async move {
        match &selector.id[..] {
            "2" => Err(failure("no such user")),
            id => Ok(object(context.full_schema(), "User", json!({"name": format!("user {id}")})) as _),
        }
    });
    let sdl = "extend type Query { users: [User] } type User implements Node { id: ID! name: String role: String }";
    let engine = module(sdl).field("Query.users", users).node("User", user).field("User.role", roles()).engine();
    let result = engine.run("{ users { role } }").await;
    let role = |id| json!({"role": format!("role of user {id}")});
    assert_eq!(json!({"users": [role(1), null, role(3), role(4)]}), data(&result));
    assert_eq!(vec!["/users[1]"], error_paths(&result));
}
