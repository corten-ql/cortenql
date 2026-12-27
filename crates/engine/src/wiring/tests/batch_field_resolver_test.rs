//! Kotlin: `BatchFieldResolverContract`, `FieldDataLoaderContract`.
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::future::join_all;
use serde_json::{json, Value};
use tokio::sync::Notify;

use crate::api::engine_value::EngineValue;
use crate::api::field_resolver_executor::FieldSelector;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::variables_resolver::ResolveContext;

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

/// A team is named after the title of the employee above, and the title of an employee contains the name of the team.
#[tokio::test]
async fn data_for_a_batch_needs_the_same_field_of_another_object() {
    let sdl = "extend type Query { employee(id: Int): Employee team(of: Int): Team }
        type Employee { id: Int team: Team teamNode: Team title: String nodeTitle: String }
        type Team implements Node { id: ID! name: String }";
    let title = |team: &'static str| {
        let title = Resolver::batch(move |selectors, _| async move {
            let mut titles = Vec::new();
            for selector in selectors {
                let employee = (selector.sync_object_value_getter)().await?;
                let of_team = match employee.get(team)?.is_null() {
                    true => String::new(),
                    false => format!(" of {}", child(&employee, team)?.text("name")?),
                };
                titles.push((selector, Ok(json!(format!("{}{of_team}", employee.int("id")?)).into())));
            }
            Ok(titles.into_iter().collect())
        });
        title.object(required("Employee", &format!("id {team} {{ name }}")))
    };
    let above = |by_node: bool| {
        let above = Resolver::new(move |call| async move {
            Ok(match call.object.int("id")? - 1 {
                0 => EngineValue::Null,
                above if by_node => call.node("Team", &above.to_string()),
                above => call.root_field("Team", "team", json!({ "of": above })),
            })
        });
        above.object(required("Employee", "id"))
    };
    let team = Resolver::new(|call| async move {
        let name = child(&call.query, "employee")?.text("title")?;
        Ok(call.new_object("Team", json!({ "name": name })))
    });
    let node = NodeResolver::new(|selector, context| async move {
        let query = format!("employee(id: {}) {{ nodeTitle }}", selector.id);
        let employee = execute_selections(&context, "Query", &query, json!({})).await?;
        let name = child(&employee, "employee")?.text("nodeTitle")?;
        Ok(object(context.full_schema(), "Team", json!({ "name": name })) as _)
    });
    let employee =
        Resolver::new(|call| async move { Ok(call.new_object("Employee", json!({"id": call.args.int("id")?}))) });
    let engine = module(sdl)
        .field("Query.employee", employee)
        .field("Query.team", team.query(required("Query", "employee(id: $of) { title }").argument("of", "of")))
        .field("Employee.team", above(false))
        .field("Employee.teamNode", above(true))
        .field("Employee.title", title("team"))
        .field("Employee.nodeTitle", title("teamNode"))
        .node("Team", node)
        .engine();
    for field in ["title", "nodeTitle"] {
        let query = format!("{{ a: employee(id: 2) {{ {field} }} b: employee(id: 3) {{ {field} }} }}");
        let answer = tokio::time::timeout(Duration::from_secs(10), engine.run(&query)).await;
        let expected = json!({"a": {field: "2 of 1"}, "b": {field: "3 of 2 of 1"}});
        assert_eq!(expected, data(&answer.expect("it waits forever")), "{field}");
    }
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

/// The same with teams that the title requires of the query type.
#[tokio::test]
async fn query_data_for_a_batch_needs_the_same_field_of_another_object() {
    let sdl = "extend type Query { employee(id: Int): Employee team(of: Int): Team }
        type Employee { id: Int title: String } type Team implements Node { id: ID! name: String }";
    let title = Resolver::batch(|selectors, _| async move {
        let mut titles = Vec::new();
        for selector in selectors {
            let id = (selector.sync_object_value_getter)().await?.int("id")?;
            let query = (selector.sync_query_value_getter)().await?;
            let title = match query.get("team")?.is_null() {
                true => id.to_string(),
                false => format!("{id} of {}", child(&query, "team")?.text("name")?),
            };
            titles.push((selector, Ok(json!(title).into())));
        }
        Ok(titles.into_iter().collect())
    });
    let id_of = |from: &ResolveContext| Ok(json!({ "of": from.object_data.int("id")? }));
    let team_of = required("Query", "team(of: $of) { name }");
    let team_of = team_of.variables_from(&["of"], required("Employee", "id"), id_of);
    let employee =
        Resolver::new(|call| async move { Ok(call.new_object("Employee", json!({"id": call.args.int("id")?}))) });
    let team = Resolver::new(|call| async move {
        Ok(match call.args.int("of")? - 1 {
            0 => EngineValue::Null,
            above => call.node("Team", &above.to_string()),
        })
    });
    let node = NodeResolver::new(|selector, context| async move {
        let query = format!("employee(id: {}) {{ title }}", selector.id);
        let employee = execute_selections(&context, "Query", &query, json!({})).await?;
        let name = child(&employee, "employee")?.text("title")?;
        Ok(object(context.full_schema(), "Team", json!({ "name": name })) as _)
    });
    let engine = module(sdl)
        .field("Query.employee", employee)
        .field("Query.team", team)
        .field("Employee.title", title.object(required("Employee", "id")).query(team_of))
        .node("Team", node)
        .engine();
    let query = "{ a: employee(id: 2) { title } b: employee(id: 3) { title } }";
    let answer = tokio::time::timeout(Duration::from_secs(10), engine.run(query)).await;
    let expected = json!({"a": {"title": "2 of 1"}, "b": {"title": "3 of 2 of 1"}});
    assert_eq!(expected, data(&answer.expect("it waits forever")));
}

/// Both titles are read behind a reference, and nothing that a resolver asked for is in between. The node of employee 3
/// gives the same reference to both places.
#[tokio::test]
async fn data_for_a_batch_behind_references_needs_the_same_field_of_another_object() {
    let sdl = "extend type Query { employee(id: Int): Employee team(of: Int): Team lead: Info info: Info }
        type Employee implements Node { id: ID! number: Int team: Team title: String }
        type Team { name: String } type Info { text: String }";
    let title = Resolver::batch(|selectors, _| async move {
        let mut titles = Vec::new();
        for selector in selectors {
            let employee = (selector.sync_object_value_getter)().await?;
            let number = employee.int("number")?;
            let title = match employee.get("team")?.is_null() {
                true => number.to_string(),
                false => format!("{number} of {}", child(&employee, "team")?.text("name")?),
            };
            titles.push((selector, Ok(json!(title).into())));
        }
        Ok(titles.into_iter().collect())
    });
    let node = NodeResolver::new(|selector, context| async move {
        let number: i64 = selector.id.parse().unwrap();
        let team = match number {
            1 => EngineValue::Null,
            _ => {
                let args = json!({ "of": number - 1 });
                EngineValue::RootFieldReference(root_field_reference(&context, "Team", "team", args))
            }
        };
        let employee = context.full_schema().schema().get_object("Employee").unwrap().clone();
        Ok(EngineObjectDataBuilder::from(employee).put("number", json!(number)).put("team", team).build() as _)
    });
    let employee = Resolver::new(|call| async move { Ok(call.node("Employee", &call.args.int("id")?.to_string())) });
    let team = Resolver::new(|call| async move {
        let name = child(&call.query, "employee")?.text("title")?;
        Ok(call.new_object("Team", json!({ "name": name })))
    });
    let info = Resolver::new(|call| async move {
        let text = child(&call.query, "employee")?.text("title")?;
        Ok(call.new_object("Info", json!({ "text": text })))
    });
    let lead = Resolver::new(|call| async move { Ok(call.root_field("Info", "info", json!({}))) });
    let engine = module(sdl)
        .field("Query.employee", employee)
        .field("Query.team", team.query(required("Query", "employee(id: $of) { title }").argument("of", "of")))
        .field("Query.lead", lead)
        .field("Query.info", info.query(required("Query", "employee(id: 3) { title }")))
        .field("Employee.title", title.object(required("Employee", "number team { name }")))
        .node("Employee", node)
        .engine();
    let query = "{ employee(id: 3) { team { name } } lead { text } }";
    let answer = tokio::time::timeout(Duration::from_secs(9), engine.run(query)).await;
    let expected = json!({"employee": {"team": {"name": "2 of 1"}}, "lead": {"text": "3 of 2 of 1"}});
    assert_eq!(expected, data(&answer.expect("it waits forever")));
}

/// The title of employee 3 needs the boss of employee 2, and that is a reference which the operation resolves as well.
/// It leads to the title of employee 1, which is in the same batch as that of employee 3.
#[tokio::test]
async fn a_query_for_a_batch_needs_a_reference_that_waits_for_the_batch() {
    let sdl = "extend type Query { emp(id: Int): Emp lead(of: Int): Lead up(to: String): Lead through(of: Int): Lead }
        type Emp implements Node { id: ID! boss: Lead title: String } type Lead { text: String }";
    let title = || {
        Resolver::batch(|selectors, context| async move {
            let mut titles = Vec::new();
            for selector in selectors {
                let id = (selector.sync_object_value_getter)().await?.text("id")?;
                let title = match id == "3" {
                    true => {
                        let emp =
                            execute_selections(&context, "Query", "emp(id: 2) { boss { text } }", json!({})).await?;
                        format!("3 below {}", child(&child(&emp, "emp")?, "boss")?.text("text")?)
                    }
                    false => id,
                };
                titles.push((selector, Ok(json!(title).into())));
            }
            Ok(titles.into_iter().collect())
        })
    };
    let lead = || {
        Resolver::new(|call| async move {
            let text = child(&call.query, "emp")?.text("title")?;
            Ok(call.new_object("Lead", json!({ "text": text })))
        })
    };
    let emp = |call: Call| async move { Ok(call.node("Emp", &call.args.int("id")?.to_string())) };
    let through = |call: Call| async move { Ok(call.root_field("Lead", "lead", call.args.clone().into())) };
    let up = |call: Call| async move { Ok(call.root_field("Lead", &call.args.text("to")?, json!({ "of": 3 }))) };
    // The boss is a reference to `lead`, or to a root field that gives such a reference.
    for path in ["lead", "through"] {
        let node = NodeResolver::new(move |_, context| async move {
            let boss = root_field_reference(&context, "Lead", path, json!({ "of": 1 }));
            let emp = context.full_schema().schema().get_object("Emp").unwrap().clone();
            Ok(EngineObjectDataBuilder::from(emp).put("boss", EngineValue::RootFieldReference(boss)).build() as _)
        });
        let engine = module(sdl)
            .field("Query.emp", Resolver::new(emp))
            .field("Query.lead", lead().query(required("Query", "emp(id: $of) { title }").argument("of", "of")))
            .field("Query.up", Resolver::new(up))
            .field("Query.through", Resolver::new(through))
            .field("Emp.title", title().object(required("Emp", "id")))
            .node("Emp", node)
            .engine();
        let query = format!("{{ up(to: \"{path}\") {{ text }} emp(id: 2) {{ boss {{ text }} }} }}");
        let answer = tokio::time::timeout(Duration::from_secs(9), engine.run(&query)).await;
        let expected = json!({"up": {"text": "3 below 1"}, "emp": {"boss": {"text": "1"}}});
        assert_eq!(expected, data(&answer.expect("it waits forever")), "{path}");
    }
}
