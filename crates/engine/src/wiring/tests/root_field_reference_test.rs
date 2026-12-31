// Ported from RootFieldReferenceResolutionContract.kt
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures_util::future::join;
use serde_json::{json, Value as JsonValue};
use tokio::sync::Notify;

use super::harness::*;
use super::selective_helpers::{pick, selective_node};
use crate::api::caller::Caller;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::runtime::execution::reference::as_object_data;

/// Resolves to a reference to the root field.
fn refer(type_name: &'static str, path: &'static str) -> Resolver {
    refer_with(type_name, path, json!({}))
}
fn refer_with(type_name: &'static str, path: &'static str, args: JsonValue) -> Resolver {
    Resolver::new(move |call| std::future::ready(Ok(call.root_field(type_name, path, args.clone()))))
}
fn failing(message: &'static str) -> Resolver {
    Resolver::new(move |_| std::future::ready(Err::<EngineValue, _>(failure(message))))
}

const PRODUCTS: &str = "
    type Review { text: String }
    type Product { name: String price: Int reviews(limit: Int!): [Review] }
    type ProductFactory @namespaceType { create(limit: Int): Product }
    type AliasFactory @namespaceType { alias: Product }
    type Factories @namespaceType { products: ProductFactory }
    extend type Query {
        _factories: Factories productFactory: ProductFactory aliasFactory: AliasFactory
        product: Product topReview: String
    }";

/// The factory makes a product. `reviews` gives as many as asked for.
fn products() -> Module {
    let reviews = Resolver::new(|call| async move {
        let review = |i| call.new_object("Review", json!({"text": format!("Review {i}")}));
        Ok((1..=call.args.int("limit")?).map(review).collect::<Vec<_>>())
    });
    module(PRODUCTS).field("Product.reviews", reviews)
}
fn widgets() -> Module {
    products().object("ProductFactory.create", json!({"name": "Widget", "price": 42}))
}

#[tokio::test]
async fn references_give_the_object_of_the_root_field() {
    let widget = json!({"product": {"name": "Widget", "price": 42}});
    for path in ["_factories.products.create", "productFactory.create"] {
        let runner = widgets().field("Query.product", refer("Product", path)).engine();
        runner.assert_data("{ product { name price } }", widget.clone()).await;
    }
    let runner = widgets()
        .field("AliasFactory.alias", refer("Product", "productFactory.create"))
        .field("Query.product", refer("Product", "aliasFactory.alias"))
        .engine();
    runner.assert_data("{ product { name price } }", widget).await;
    let runner = products()
        .object("ProductFactory.create", json!({"name": "Widget", "price": null}))
        .field("Query.product", refer("Product", "productFactory.create"))
        .engine();
    let expected = json!({"product": {"name": "Widget", "price": null}});
    runner.assert_data("{ product { name price } }", expected).await;
}

#[tokio::test]
async fn a_reference_gives_the_object_if_everything_below_it_is_skipped() {
    let runner = widgets().field("Query.product", refer("Product", "productFactory.create")).engine();
    runner.assert_data("{ product { name @include(if: false) } }", json!({"product": {}})).await;
}

#[tokio::test]
async fn variables_of_the_operation_reach_the_object() {
    let runner = widgets().field("Query.product", refer("Product", "productFactory.create")).engine();
    let query = "query($price: Boolean!, $n: Int!) {
        product { name price @include(if: $price) reviews(limit: $n) { text } } }";
    let result = runner.run_with(query, json!({"price": true, "n": 2})).await;
    let reviews = json!([{"text": "Review 1"}, {"text": "Review 2"}]);
    assert_eq!(json!({"product": {"name": "Widget", "price": 42, "reviews": reviews}}), data(&result));
    let query = "query($price: Boolean!) { product { name price @include(if: $price) } }";
    let result = runner.run_with(query, json!({"price": false})).await;
    assert_eq!(json!({"product": {"name": "Widget"}}), data(&result));

    // The argument of the reference has the name of a variable.
    let create = Resolver::new(|call| async move {
        Ok(call.new_object("Product", json!({"name": format!("Widget-{}", call.args.int("limit")?)})))
    });
    let runner = products()
        .field("ProductFactory.create", create)
        .field("Query.product", refer_with("Product", "productFactory.create", json!({"limit": 999})))
        .engine();
    let query = "query($limit: Int!) { product { name reviews(limit: $limit) { text } } }";
    let result = runner.run_with(query, json!({"limit": 2})).await;
    assert_eq!(json!({"product": {"name": "Widget-999", "reviews": reviews}}), data(&result));
}

#[tokio::test]
async fn required_selections_go_through_references() {
    let count = Resolver::new(|call| async move {
        let reviews = child(&call.query, "product")?.get("reviews")?;
        let EngineValue::List(reviews) = reviews else { return Err(failure("not a list")) };
        Ok(json!(format!("{} reviews", reviews.len())))
    });
    let selections = required("Query", "product { reviews(limit: $limit) { text } }")
        .variables(&["limit"], |_| Ok(json!({"limit": 3})));
    let runner = widgets()
        .field("Query.product", refer("Product", "productFactory.create"))
        .field("Query.topReview", count.query(selections))
        .engine();
    runner.assert_data("{ topReview }", json!({"topReview": "3 reviews"})).await;
}

#[tokio::test]
async fn factories_have_required_selections() {
    let sdl = "type Product { objectName: String queryName: String }
        type ProductFactory @namespaceType { defaultName: String create: Product }
        extend type Query { defaultProductName: String productFactory: ProductFactory product: Product }";
    let create = Resolver::new(|call| async move {
        let names = json!({
            "objectName": call.object.text("defaultName")?, "queryName": call.query.text("defaultProductName")?,
        });
        Ok(call.new_object("Product", names))
    });
    let create = create.object(required("ProductFactory", "defaultName"));
    let create = create.query(required("Query", "defaultProductName"));
    let runner = module(sdl)
        .value("ProductFactory.defaultName", json!("DefaultWidget"))
        .value("Query.defaultProductName", json!("QueryWidget"))
        .field("ProductFactory.create", create)
        .field("Query.product", refer("Product", "productFactory.create"))
        .engine();
    let expected = json!({"product": {"objectName": "DefaultWidget", "queryName": "QueryWidget"}});
    runner.assert_data("{ product { objectName queryName } }", expected).await;
}

/// `color` makes a color, and `broken` fails.
fn colors() -> Module {
    let sdl = "type Color { name: String } type Painting { title: String color: Color }
        type ColorFactory @namespaceType { create(name: String): Color broken: Color }
        extend type Query { colorFactory: ColorFactory painting: Painting one: Color other: Color colors: [Color] }";
    let create =
        Resolver::new(|call| async move { Ok(call.new_object("Color", json!({"name": call.args.json("name")?}))) });
    module(sdl).field("ColorFactory.create", create).field("ColorFactory.broken", failing("no color"))
}
fn painting(color: &'static str) -> Resolver {
    Resolver::new(move |call| async move {
        let color = call.root_field("Color", color, json!({"name": "Red"}));
        let painting = call.context.full_schema().schema().get_object("Painting").unwrap();
        let mut data = EngineObjectDataBuilder::from(painting.clone());
        data.put("title", EngineValue::from(json!("Sunset")));
        data.put("color", color);
        Ok(EngineValue::from(data.build()))
    })
}

#[tokio::test]
async fn references_inside_a_result() {
    let query = "{ painting { title color { name } } }";
    let runner = colors().field("Query.painting", painting("colorFactory.create")).engine();
    runner.assert_data(query, json!({"painting": {"title": "Sunset", "color": {"name": "Red"}}})).await;

    let runner = colors().field("Query.painting", painting("colorFactory.broken")).engine();
    let result = runner.run(query).await;
    assert_eq!(json!({"painting": {"title": "Sunset", "color": null}}), data(&result));
    assert_eq!(["/painting/color"], error_paths(&result)[..]);
}

#[tokio::test]
async fn failures_appear_at_the_reference() {
    let runner = colors()
        .field("Query.one", refer_with("Color", "colorFactory.create", json!({"name": "Red"})))
        .field("Query.other", refer("Color", "colorFactory.broken"))
        .engine();
    let result = runner.run("{ one { name } other { name } }").await;
    assert_eq!(json!({"one": {"name": "Red"}, "other": null}), data(&result));
    let [error] = &errors(&result)[..] else { panic!("{:?}", result.errors) };
    assert!(error.starts_with("/other: ") && error.contains("no color"), "{error}");
}

#[tokio::test]
async fn equal_and_distinct_references() {
    let references = Resolver::new(|call| async move {
        let refer = |name| call.root_field("Color", "colorFactory.create", json!({ "name": name }));
        Ok(["Red", "Red", "Blue"].map(refer).to_vec())
    });
    let runner = colors().field("Query.colors", references).engine();
    let expected = json!({"colors": [{"name": "Red"}, {"name": "Red"}, {"name": "Blue"}]});
    runner.assert_data("{ colors { name } }", expected).await;
}

#[tokio::test]
async fn failed_checks_on_the_way_to_the_field() {
    for (coordinate, expected_calls) in [("ColorFactory.create", None), ("Query.colorFactory", Some(0))] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let sdl = "type Color { name: String } type ColorFactory @namespaceType { create: Color }
            extend type Query { colorFactory: ColorFactory one: Color }";
        let create = Resolver::new(move |call| {
            counter.fetch_add(1, Ordering::SeqCst);
            async move { Ok(call.new_object("Color", json!({"name": "secret"}))) }
        });
        let runner = module(sdl)
            .field("ColorFactory.create", create)
            .checker(coordinate, Checker::denying("access denied"))
            .field("Query.one", refer("Color", "colorFactory.create"))
            .engine();
        let result = runner.run("{ one { name } }").await;
        assert_eq!(json!({"one": null}), data(&result), "{coordinate}");
        let [error] = &errors(&result)[..] else { panic!("{coordinate}: {:?}", result.errors) };
        assert!(error.starts_with("/one: ") && error.contains("access denied"), "{error}");
        if let Some(expected) = expected_calls {
            assert_eq!(expected, calls.load(Ordering::SeqCst), "{coordinate}");
        }
    }
}

const FOO: &str = "type Foo implements Node { id: ID! x: Int } type FooFactory @namespaceType { get: Foo }
    extend type Query { fooFactory: FooFactory foo1: Foo foo2: Foo }";

#[tokio::test]
async fn references_to_nodes_and_from_nodes() {
    let node = |id: &'static str| Resolver::new(move |call| async move { Ok(call.node("Foo", id)) });
    let by_id = NodeResolver::new(|selector, context| async move {
        Ok(object(context.full_schema(), "Foo", json!({"id": selector.id, "x": 1})))
    });
    let runner = module(FOO)
        .field("FooFactory.get", node("p1"))
        .node("Foo", by_id)
        .field("Query.foo1", refer("Foo", "fooFactory.get"))
        .field("Query.foo2", node("p2"))
        .engine();
    let expected = json!({"foo1": {"id": "p1", "x": 1}, "foo2": {"id": "p2", "x": 1}});
    runner.assert_data("{ foo1 { id x } foo2 { id x } }", expected).await;

    let to_field = NodeResolver::batch(|selectors, context| async move {
        each(selectors, |_| {
            let reference = root_field_reference(&context, "Foo", "foo2", json!({}));
            Ok(as_object_data(&EngineValue::RootFieldReference(reference)).unwrap())
        })
    });
    let runner =
        module(FOO).field("Query.foo1", node("0")).object("Query.foo2", json!({"x": 2})).node("Foo", to_field).engine();
    runner.assert_data("{ foo1 { x } }", json!({"foo1": {"x": 2}})).await;
}

/// All posts are the same node, so they share the reference to its owner. `at` says after how many milliseconds.
const POSTS: &str = "type Post implements Node { id: ID! owner: Person } type Person { name: String email: String }
    extend type Query { post(at: Int): Post person: Person impatient: Int }";
fn posts() -> Module {
    let post = NodeResolver::new(|_, context| async move {
        let owner = root_field_reference(&context, "Person", "person", json!({}));
        let mut post =
            EngineObjectDataBuilder::from(context.full_schema().schema().get_object("Post").unwrap().clone());
        Ok(post.put("owner", EngineValue::RootFieldReference(owner)).build() as Arc<_>)
    });
    let refer = Resolver::new(|call| async move {
        tokio::time::sleep(Duration::from_millis(call.args.int("at")? as u64)).await;
        Ok(call.node("Post", "1"))
    });
    module(POSTS).node("Post", post).field("Query.post", refer)
}

#[tokio::test]
async fn a_selective_resolver_is_told_what_each_place_needs() {
    let person = Resolver::new(|call| async move {
        let selections = call.selections.clone().unwrap();
        let mut fields = json!({});
        for field in ["name", "email"] {
            if selections.contains_field("Person", field)? {
                fields[field] = json!(field.to_uppercase());
            }
        }
        Ok(call.new_object("Person", fields))
    });
    let runner = posts().field("Query.person", person.selective()).engine();
    let expected = json!({"a": {"owner": {"name": "NAME"}}, "b": {"owner": {"email": "EMAIL"}}});
    runner.assert_data("{ a: post(at: 1) { owner { name } } b: post(at: 2) { owner { email } } }", expected).await;
}

/// Both places have the same reference, and its root field gives another one, or a node.
#[tokio::test]
async fn a_selective_resolver_behind_other_references_is_told_what_each_place_needs() {
    let sdl = "extend type Query { pair: Pair me: User same: User user: User byId: User } type Pair { a: User b: User }
        type User implements Node { id: ID! name: String email: String }";
    // The user with the email takes longer.
    async fn user(selections: Arc<dyn EngineSelectionSet>, id: Option<&str>) -> Outcome<JsonValue> {
        let has_email = selections.contains_field("User", "email")?;
        if has_email {
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        let user = if has_email { json!({"email": "EMAIL"}) } else { json!({"name": "NAME"}) };
        Ok(id.map_or(user.clone(), |id| json!({"id": id, "name": user["name"], "email": user["email"]})))
    }
    for target in ["user", "byId"] {
        let pair = Resolver::new(|call| async move {
            let me = call.root_field("User", "me", json!({}));
            let pair = call.context.full_schema().schema().get_object("Pair").unwrap().clone();
            Ok(EngineValue::from(EngineObjectDataBuilder::from(pair).put("a", me.clone()).put("b", me).build()))
        });
        let by_field = Resolver::new(|call| async move {
            let user = user(call.selections.clone().unwrap(), Some("1")).await?;
            Ok(call.new_object("User", user))
        });
        let by_id = NodeResolver::new(|selector, context| async move {
            let user = user(selector.selections.clone(), None).await?;
            Ok(object(context.full_schema(), "User", user) as _)
        });
        let runner = module(sdl)
            .field("Query.pair", pair)
            .field("Query.me", refer("User", "same"))
            .field("Query.same", refer("User", target))
            .field("Query.user", by_field.selective())
            .field("Query.byId", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
            .node("User", by_id.selective())
            .engine();
        let expected = json!({"pair": {"a": {"name": "NAME", "id": "1"}, "b": {"id": "1", "email": "EMAIL"}}});
        runner.assert_data("{ pair { a { name id } b { id email } } }", expected).await;
    }
}

/// The place that comes first gets an error, because of what it selects.
#[tokio::test]
async fn a_failure_of_one_place_is_not_that_of_the_others() {
    let sdl = "extend type Query { pair: Pair me: User user: User } type Pair { a: User b: User }
        type User { name: String email: String }";
    let pair = Resolver::new(|call| async move {
        let me = call.root_field("User", "me", json!({}));
        let pair = call.context.full_schema().schema().get_object("Pair").unwrap().clone();
        Ok(EngineValue::from(EngineObjectDataBuilder::from(pair).put("a", me.clone()).put("b", me).build()))
    });
    let user = Resolver::new(|call| async move {
        if call.selections.clone().unwrap().contains_field("User", "email")? {
            return Err(failure("no email"));
        }
        Ok(call.new_object("User", json!({"name": "Ada"})))
    });
    let runner = module(sdl).field("Query.pair", pair).field("Query.me", refer("User", "user"));
    let runner = runner.field("Query.user", user.selective()).engine();
    for query in ["{ pair { a { name } b { email } } }", "{ pair { b { email } a { name } } }"] {
        let result = runner.run(query).await;
        assert_eq!(json!({"pair": {"a": {"name": "Ada"}, "b": null}}), data(&result));
        assert_eq!(vec!["/pair/b"], error_paths(&result));
    }
}

/// The resolvers make their references once and give them for each request.
/// A query of a resolver does not wait for the place that resolves the reference, but it resolves it only for itself.
#[tokio::test]
async fn a_failure_in_a_query_of_a_resolver_is_not_that_of_the_others() {
    let (is_running, has_failed) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (starts, may_end, calls) = (is_running.clone(), has_failed.clone(), Arc::new(AtomicUsize::new(0)));
    let lead = Resolver::new(move |call| {
        let (starts, may_end, count) = (starts.clone(), may_end.clone(), calls.fetch_add(1, Ordering::SeqCst));
        async move {
            if count > 0 {
                return Err(failure("the service is busy"));
            }
            starts.notify_one();
            may_end.notified().await;
            Ok(call.new_object("Lead", json!({ "text": "fine" })))
        }
    });
    let other = Resolver::new(move |call| {
        let (is_running, has_failed) = (is_running.clone(), has_failed.clone());
        async move {
            is_running.notified().await;
            let is_err = match call.run_query("emp { boss { more: text } }", json!({})).await {
                Ok(data) => child(&child(&data, "emp")?, "boss").is_err(),
                Err(_) => true,
            };
            has_failed.notify_one();
            Ok(json!(is_err))
        }
    });
    let sdl = "extend type Query { emp: Emp lead: Lead other: Boolean }
        type Emp implements Node { id: ID! boss: Lead } type Lead { text: String }";
    let node = NodeResolver::new(|_, context| async move {
        let boss = EngineValue::RootFieldReference(root_field_reference(&context, "Lead", "lead", json!({})));
        let emp = context.full_schema().schema().get_object("Emp").unwrap().clone();
        Ok(EngineObjectDataBuilder::from(emp).put("boss", boss).build() as _)
    });
    let runner = module(sdl)
        .field("Query.emp", Resolver::new(|call| async move { Ok(call.node("Emp", "1")) }))
        .field("Query.lead", lead)
        .field("Query.other", other)
        .node("Emp", node)
        .engine();
    let boss = json!({ "boss": { "text": "fine" } });
    let expected = json!({ "emp": boss, "e2": boss, "other": true });
    runner.assert_data("{ emp { boss { text } } e2: emp { boss { text } } other }", expected).await;
}

#[tokio::test]
async fn references_that_a_resolver_keeps() {
    let sdl = "extend type Query { one: User two: User three: User user: User }
        type User implements Node { id: ID! name: String }";
    let keep = |path: Option<&'static str>| {
        let kept = Arc::new(OnceLock::new());
        Resolver::new(move |call| {
            let make = || path.map_or_else(|| call.node("User", "1"), |path| call.root_field("User", path, json!({})));
            std::future::ready(Ok(kept.get_or_init(make).clone()))
        })
    };
    let user = NodeResolver::new(|_, context| async move {
        Ok(object(context.full_schema(), "User", json!({"name": "Ada"})) as _)
    });
    let runner = module(sdl)
        .field("Query.one", keep(Some("two")))
        .field("Query.two", keep(Some("three")))
        .field("Query.three", keep(Some("user")))
        .field("Query.user", keep(None))
        .node("User", user)
        .engine();
    for query in ["{ user: one { name } }", "{ user: one { name } two { name } }", "{ user: two { id name } }"] {
        let result = runner.run(query).await;
        assert_eq!(Vec::<String>::new(), errors(&result), "{query}");
        assert_eq!("Ada", data(&result)["user"]["name"], "{query}");
    }
}

/// The viewer is the user of the request. The first one takes longer, so the requests overlap.
#[tokio::test]
async fn a_reference_that_a_resolver_keeps_is_not_shared_by_requests() {
    let kept = Arc::new(OnceLock::new());
    let page = Resolver::new(move |call| {
        let page = kept.get_or_init(|| {
            let page = call.context.full_schema().schema().get_object("Page").unwrap().clone();
            let viewer = call.root_field("User", "viewer", json!({}));
            EngineValue::from(EngineObjectDataBuilder::from(page).put("viewer", viewer).build())
        });
        std::future::ready(Ok(page.clone()))
    });
    let viewer = Resolver::new(|call| async move {
        let context = call.context.request_context().unwrap().clone();
        let name = *context.downcast_ref::<&'static str>().unwrap();
        tokio::time::sleep(Duration::from_millis(if name == "Ada" { 60 } else { 30 })).await;
        Ok(call.new_object("User", json!({ "name": name })))
    });
    let sdl = "extend type Query { page: Page viewer: User } type Page { viewer: User } type User { name: String }";
    let runner = module(sdl).field("Query.page", page).field("Query.viewer", viewer).engine();
    let query = "{ page { a: viewer { name } b: viewer { name } } }";
    let results = join(runner.run_for(query, "Ada"), runner.run_for(query, "Bob")).await;
    for (result, name) in [(results.0, "Ada"), (results.1, "Bob")] {
        assert_eq!(json!({"page": {"a": {"name": name}, "b": {"name": name}}}), data(&result));
    }
}

/// The second mutation gives the same reference as the first one.
#[tokio::test]
async fn a_reference_that_a_resolver_keeps_is_loaded_again_after_a_mutation() {
    let (kept, name) = (Arc::new(OnceLock::new()), Arc::new(AtomicUsize::new(0)));
    let current = name.clone();
    let rename = Resolver::new(move |call| {
        name.fetch_add(1, Ordering::SeqCst);
        std::future::ready(Ok(kept.get_or_init(|| call.root_field("User", "viewer", json!({}))).clone()))
    });
    let viewer = Resolver::new(move |call| {
        let name = current.load(Ordering::SeqCst).to_string();
        std::future::ready(Ok(call.new_object("User", json!({ "name": name }))))
    });
    let sdl = "extend type Query { viewer: User } type User { name: String } extend type Mutation { rename: User }";
    let runner = module(sdl).field("Mutation.rename", rename).field("Query.viewer", viewer).engine();
    let expected = json!({"a": {"name": "1"}, "b": {"name": "2"}});
    runner.assert_data("mutation { a: rename { name } b: rename { name } }", expected).await;
}

/// The second mutation makes the first one's reference old while its access check still runs.
#[tokio::test]
async fn a_mutation_gives_a_reference_while_the_next_one_runs() {
    let sdl = "extend type Query { user: User other: Int }
        type User implements Node { id: ID! name: String level: Int }
        extend type Mutation { rename: User touch: Int }";
    let level = Resolver::new(|_| async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        Ok(json!(3))
    });
    let touch = Resolver::new(|call| async move {
        tokio::time::sleep(Duration::from_millis(30)).await;
        call.run_query("other", json!({})).await?.json("other")
    });
    let runner = module(sdl)
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .node(
            "User",
            NodeResolver::new(|_, context| async move {
                tokio::time::sleep(Duration::from_millis(20)).await;
                Ok(object(context.full_schema(), "User", json!({ "name": "Ada" })) as _)
            }),
        )
        .value("Query.other", json!(1))
        .field("Mutation.rename", refer("User", "user"))
        .field("Mutation.touch", touch)
        .field("User.level", level.object(required("User", "name")))
        .type_checker("User", Checker::allowing().requiring("user", required("User", "level")))
        .engine();
    let expected = json!({"rename": {"__typename": "User"}, "touch": 1});
    runner.assert_data("mutation { rename { __typename } touch }", expected).await;
}

/// The operation does not know what the root field behind the reference requires of the same node.
#[tokio::test]
async fn a_reference_requires_other_fields_of_a_selective_node_than_the_operation() {
    let sdl = "extend type Query { user: User top: Item item: Item }
        extend type Query { topOfObject: Item itemOfObject: Item }
        type User implements Node { id: ID! name: String level: Int }
        type Item { text: String }";
    let item = Resolver::new(|call| async move {
        let name = child(&call.query, "user")?.text("name")?;
        Ok(call.new_object("Item", json!({ "text": name })))
    });
    let item_of_object = Resolver::new(|call| async move {
        let name = child(&call.object, "user")?.text("name")?;
        Ok(call.new_object("Item", json!({ "text": name })))
    });
    let fields = json!({ "name": "Ada", "level": 3 });
    let runner = module(sdl)
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .node("User", selective_node("User", move |_, selections| Ok(pick(selections, "User", fields.clone()))))
        .field("Query.top", refer("Item", "item"))
        .field("Query.item", item.query(required("Query", "user { name }")))
        .field("Query.topOfObject", refer("Item", "itemOfObject"))
        .field("Query.itemOfObject", item_of_object.object(required("Query", "user { name }")))
        .engine();
    for query in ["user { level } top { text }", "top { text } user { level }"] {
        let expected = json!({ "user": { "level": 3 }, "top": { "text": "Ada" } });
        runner.assert_data(&format!("{{ {query} }}"), expected.clone()).await;
        runner.assert_data(&format!("{{ {} }}", query.replace("top", "top: topOfObject")), expected).await;
    }
}

/// The resolver leaves out an input field, and a required selection of the root field uses it as a variable.
#[tokio::test]
async fn input_fields_that_a_reference_leaves_out_have_their_defaults() {
    let sdl = "input Filter { onlyMine: Boolean = true limit: Int! = 2 }
        extend type Query { feed(filter: Filter!): Feed posts(onlyMine: Boolean, limit: Int!): String top: Feed }
        type Feed { text: String }";
    let posts =
        Resolver::new(|call| async move { Ok(json!(format!("{} {}", call.args["onlyMine"], call.args["limit"]))) });
    let feed =
        Resolver::new(|call| async move { Ok(call.new_object("Feed", json!({ "text": call.query.text("posts")? }))) });
    let needs = required("Query", "posts(onlyMine: $onlyMine, limit: $limit)");
    let needs = needs.argument("onlyMine", "filter.onlyMine").argument("limit", "filter.limit");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let checker = Checker::new(move |args, _| {
        log.lock().unwrap().push(args["filter"].clone());
        Ok(())
    });
    let runner = module(sdl)
        .field("Query.posts", posts)
        .field("Query.feed", feed.query(needs))
        .field("Query.top", refer_with("Feed", "feed", json!({ "filter": { "limit": 3 } })))
        .checker("Query.feed", checker)
        .engine();
    for query in ["{ feed: top { text } }", "{ feed(filter: { limit: 3 }) { text } }"] {
        runner.assert_data(query, json!({ "feed": { "text": "true 3" } })).await;
    }
    let filter = json!({ "limit": 3, "onlyMine": true });
    assert_eq!(vec![filter.clone(), filter], *seen.lock().unwrap());
}

/// The resolver behind the reference is told what the client selects, with the values of variables in it.
#[tokio::test]
async fn keys_of_a_json_argument_below_a_reference_are_only_data() {
    let sdl = "extend type Query { viewer: Viewer me: Viewer } type Viewer { secret: Int track(event: JSON): JSON }";
    let told = Arc::new(Mutex::new(Vec::new()));
    let log = told.clone();
    let viewer = Resolver::new(move |call| {
        let selections = call.selections.as_ref().unwrap().selections();
        log.lock().unwrap().extend(selections.iter().map(|selection| selection.field_name.clone()));
        async move { Ok(call.new_object("Viewer", json!({ "secret": 1 }))) }
    });
    let track = Resolver::new(|call| async move { Ok(json!(call.args)["event"].clone()) });
    let runner = module(sdl)
        .field("Query.viewer", viewer.selective())
        .field("Query.me", refer("Viewer", "viewer"))
        .field("Viewer.track", track)
        .engine();
    for key in ["name", "content-type", "", "b: 1}) secret track(event: {c"] {
        let event = json!({ key: 1 });
        let result = runner.run_with("query($e: JSON) { me { track(event: $e) } }", json!({ "e": event })).await;
        assert_eq!((json!({ "me": { "track": event } }), vec![]), (data(&result), errors(&result)));
        assert_eq!(["track"], told.lock().unwrap().drain(..).collect::<Vec<_>>()[..], "{key}");
    }
}

/// Each package needs all packages after it. The references to one package share what it requires.
#[tokio::test]
async fn references_that_many_others_need_are_resolved_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let sdl = "extend type Query { package(id: Int): Package needs(of: Int): [Package] } type Package { size: Int }";
    let needs = Resolver::new(move |call| {
        counter.fetch_add(1, Ordering::SeqCst);
        async move {
            let needed = call.args.int("of")? + 1..30;
            Ok(needed.map(|id| call.root_field("Package", "package", json!({ "id": id }))).collect::<Vec<_>>())
        }
    });
    let package = Resolver::new(|call| async move {
        let EngineValue::List(needed) = call.query.get("needs")? else { panic!("expected a list") };
        Ok(call.new_object("Package", json!({ "size": needed.len() })))
    });
    let runner = module(sdl)
        .field("Query.needs", needs)
        .field("Query.package", package.query(required("Query", "needs(of: $id) { size }").argument("id", "id")))
        .engine();
    runner.assert_data("{ package(id: 0) { size } }", json!({ "package": { "size": 29 } })).await;
    assert_eq!(30, calls.load(Ordering::SeqCst));
}

/// The arguments decide what the root field requires, and both references read the same node.
#[tokio::test]
async fn references_with_other_arguments_require_other_fields_of_a_selective_node() {
    let sdl = "extend type Query { user: User short: Item long: Item item(isLong: Boolean!): Item }
        type User implements Node { id: ID! name: String level: Int }
        type Item { text: String }";
    let item = Resolver::new(|call| async move {
        let user = child(&call.query, "user")?;
        let text = match call.args["isLong"] == json!(true) {
            true => format!("{} {}", user.text("name")?, user.int("level")?),
            false => user.text("name")?,
        };
        Ok(call.new_object("Item", json!({ "text": text })))
    });
    let item_with = |is_long: bool| {
        Resolver::new(move |call| async move { Ok(call.root_field("Item", "item", json!({ "isLong": is_long }))) })
    };
    let needs = required("Query", "user { name level @include(if: $isLong) }").argument("isLong", "isLong");
    let fields = json!({ "name": "Ada", "level": 3 });
    let runner = module(sdl)
        .field("Query.user", Resolver::new(|call| async move { Ok(call.node("User", "1")) }))
        .node("User", selective_node("User", move |_, selections| Ok(pick(selections, "User", fields.clone()))))
        .field("Query.short", item_with(false))
        .field("Query.long", item_with(true))
        .field("Query.item", item.query(needs))
        .engine();
    for query in ["{ short { text } long { text } }", "{ long { text } short { text } }"] {
        runner.assert_data(query, json!({ "short": { "text": "Ada" }, "long": { "text": "Ada 3" } })).await;
    }
}

/// Reads of the query type are shared by all references to a root field.
#[tokio::test]
async fn a_list_of_references_loads_what_they_require_once() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let viewer = Resolver::new(move |call| {
        counter.fetch_add(1, Ordering::SeqCst);
        std::future::ready(Ok(call.new_object("User", json!({ "name": "Ada" }))))
    });
    let item = Resolver::new(|call| async move {
        let text = format!("{} {}", child(&call.query, "viewer")?.text("name")?, call.args.int("at")?);
        Ok(call.new_object("Item", json!({ "text": text })))
    });
    let items = |call: Call| async move {
        Ok((0..20).map(|at| call.root_field("Item", "item", json!({ "at": at }))).collect::<Vec<_>>())
    };
    let sdl = "extend type Query { viewer: User items: [Item] item(at: Int): Item }
        type User { name: String } type Item { text: String }";
    let runner = module(sdl)
        .field("Query.viewer", viewer)
        .field("Query.items", Resolver::new(items))
        .field("Query.item", item.query(required("Query", "viewer { name }")))
        .engine();
    let result = runner.run("{ items { text } }").await;
    assert_eq!("Ada 19", data(&result)["items"][19]["text"]);
    assert_eq!(1, calls.load(Ordering::SeqCst));
}

#[tokio::test]
async fn a_place_that_gives_up_does_not_fail_the_others() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let person = Resolver::new(move |call| {
        counter.fetch_add(1, Ordering::SeqCst);
        async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            Ok(call.new_object("Person", json!({"name": "Ada"})))
        }
    });
    let impatient = Resolver::new(|call| async move {
        let query = call.run_query("post(at: 0) { owner { name } }", json!({}));
        Ok(json!(tokio::time::timeout(Duration::from_millis(50), query).await.map_or(0, |_| 1)))
    });
    let runner = posts().field("Query.person", person).field("Query.impatient", impatient).engine();
    let query = "{ impatient a: post(at: 20) { owner { name } } b: post(at: 25) { owner { name } } }";
    let ada = json!({"owner": {"name": "Ada"}});
    runner.assert_data(query, json!({"impatient": 0, "a": ada, "b": ada})).await;
    assert!(calls.load(Ordering::SeqCst) <= 2);
}

/// Nothing on the way to the field may run if the reference is wrong.
#[tokio::test]
async fn wrong_references_fail_before_anything_is_resolved() {
    let checks = Arc::new(AtomicUsize::new(0));
    let seen = checks.clone();
    let checker = Checker::new(move |_, _| {
        seen.fetch_add(1, Ordering::SeqCst);
        Ok(())
    });
    let sdl = PRODUCTS.replace("product: Product", "product: Product missing: Product nowhere: Product wrong: Product");
    let runner = module(&sdl)
        .object("ProductFactory.create", json!({"name": "Widget"}))
        .field("Query.product", refer_with("Product", "productFactory.create", json!({"limit": 1})))
        .field("Query.missing", refer("Product", "productFactory.missing"))
        .field("Query.nowhere", refer("Product", "productFactory.create.name.create"))
        .field("Query.wrong", refer_with("Product", "productFactory.create", json!({"limit": "many"})))
        .checker("Query.productFactory", checker)
        .engine();
    for (field, message) in [
        ("missing", "leads to `missing`, which ProductFactory does not have"),
        ("nowhere", "namespace `name` is not an object"),
        ("wrong", "Variable 'limit' has an invalid value"),
    ] {
        let result = runner.run(&format!("{{ {field} {{ name }} }}")).await;
        let errors = errors(&result);
        assert!(errors.len() == 1 && errors[0].contains(message), "{field}: {errors:?}");
    }
    assert_eq!(0, checks.load(Ordering::SeqCst));
    runner.assert_data("{ product { name } }", json!({"product": {"name": "Widget"}})).await;
    assert_eq!(1, checks.load(Ordering::SeqCst));
}

#[tokio::test]
async fn references_to_null() {
    // The checker would fail without an object.
    let checker = || {
        let has_id = |_, data: CheckerData| data["default"].text("id").map(drop);
        Checker::new(has_id).requiring("default", required("Foo", "id"))
    };
    for (field_type, expected, paths) in [("Foo", json!({"foo1": null}), &[][..]), ("Foo!", json!(null), &["/foo1"])] {
        let runner = module(&FOO.replace("foo1: Foo", &format!("foo1: {field_type}")))
            .value("FooFactory.get", json!(null))
            .field("Query.foo1", refer("Foo", "fooFactory.get"))
            .type_checker("Foo", checker())
            .engine();
        let result = runner.run("{ foo1 { x } }").await;
        assert_eq!(expected, data(&result), "{field_type}");
        assert_eq!(paths, error_paths(&result), "{field_type}");
    }
}

/// No resolver may get data below an object that is not there, or that the client may not see.
#[tokio::test]
async fn references_that_lead_to_no_object_through_others() {
    let sdl = "type Foo implements Node { id: ID! name: String secret: String }
        extend type Query { denied: Foo broken: Foo empty: Foo missing: Foo
            toDenied: Foo toBroken: Foo toEmpty: Foo toMissing: Foo
            twice: Foo }";
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let secret = Resolver::new(move |call| {
        let seen = seen.clone();
        async move {
            call.object.text("name")?;
            seen.fetch_add(1, Ordering::SeqCst);
            Ok(json!("secret"))
        }
    });
    let node = NodeResolver::new(|_, _| async { Err(failure("no such node")) });
    let runner = module(sdl)
        .object("Query.denied", json!({"name": "foo"}))
        .checker("Query.denied", Checker::denying("denied"))
        .field("Query.broken", failing("broken"))
        .value("Query.empty", json!(null))
        .field("Query.missing", Resolver::new(|call| async move { Ok(call.node("Foo", "9")) }))
        .node("Foo", node)
        .field("Query.toDenied", refer("Foo", "denied"))
        .field("Query.toBroken", refer("Foo", "broken"))
        .field("Query.toEmpty", refer("Foo", "empty"))
        .field("Query.toMissing", refer("Foo", "missing"))
        .field("Query.twice", refer("Foo", "toDenied"))
        .field("Foo.secret", secret.object(required("Foo", "name")))
        .engine();
    for (field, message) in [
        ("toDenied", Some("denied")),
        ("toBroken", Some("broken")),
        ("toEmpty", None),
        ("toMissing", Some("no such node")),
        ("twice", Some("denied")),
    ] {
        let result = runner.run(&format!("{{ {field} {{ __typename secret }} }}")).await;
        assert_eq!(json!({ field: null }), data(&result), "{field}");
        let errors = errors(&result);
        assert_eq!(errors.len(), message.iter().count(), "{errors:?}");
        for (error, message) in errors.iter().zip(message) {
            assert!(error.starts_with(&format!("/{field}: ")) && error.contains(message), "{error}");
        }
    }
    assert_eq!(0, calls.load(Ordering::SeqCst));
}

/// The callers that the resolvers saw, by the name of the resolver.
type Callers = Arc<Mutex<BTreeMap<&'static str, Vec<Option<String>>>>>;
fn note(callers: &Callers, name: &'static str, call: &Call) {
    let show = |caller: &Caller| {
        let module = caller.module_name.as_ref().map(|module| format!("{module}:")).unwrap_or_default();
        format!("{module}{}.{}", caller.type_name, caller.field_name.as_deref().unwrap_or("-"))
    };
    let caller = call.context.field_scope().caller.as_deref().map(show);
    callers.lock().unwrap().entry(name).or_default().push(caller);
}
/// Gives the required field with a prefix, or nothing without one.
fn text(callers: &Callers, name: &'static str, from: Option<&'static str>) -> Resolver {
    let callers = callers.clone();
    let resolver = Resolver::new(move |call| {
        note(&callers, name, &call);
        async move {
            let inner = from.map_or(Ok(String::new()), |from| call.object.text(from))?;
            Ok(json!(format!("{name}({inner})")))
        }
    });
    match from {
        Some(from) => resolver.object(required("Text", from)),
        None => resolver,
    }
}

#[tokio::test]
async fn callers_are_the_resolvers_that_made_the_object() {
    let sdl = "type Text { source: String normalized: String rendered: String localized: String }
        type TextFactory @namespaceType { create: Text }
        type Highlight { title: Text } type Page { highlights: [Highlight] }
        extend type Query { textFactory: TextFactory plain: Text description: Text page: Page }";
    let callers = Callers::default();
    let noted = callers.clone();
    let create = Resolver::new(move |call| {
        note(&noted, "create", &call);
        async move { Ok(call.new_object("Text", json!({"source": "hello"}))) }
    });
    let highlights = Resolver::new(|call| async move {
        let highlight = call.context.full_schema().schema().get_object("Highlight").unwrap();
        let mut data = EngineObjectDataBuilder::from(highlight.clone());
        data.put("title", call.root_field("Text", "textFactory.create", json!({})));
        Ok(vec![EngineValue::from(data.build())])
    });
    let runner = module(sdl)
        .field("TextFactory.create", create)
        .field("Text.normalized", text(&callers, "normalized", Some("source")))
        .field("Text.rendered", text(&callers, "rendered", Some("normalized")))
        .field("Text.localized", text(&callers, "localized", Some("rendered")))
        .object("Query.plain", json!({"source": "plain"}))
        .field("Query.description", refer("Text", "textFactory.create"))
        .object("Query.page", json!({}))
        .field("Page.highlights", highlights.of_module("pages"))
        .engine();
    let localized = |source: &str| json!({"localized": format!("localized(rendered(normalized({source})))")});
    let seen_by = |names: &[&'static str], caller: &str| {
        let seen = names.iter().map(|name| (*name, vec![Some(caller.to_owned())])).collect::<BTreeMap<_, _>>();
        // Each is called once, also for the required selections of others.
        assert_eq!(seen, std::mem::take(&mut *callers.lock().unwrap()));
    };
    runner.assert_data("{ plain { localized } }", json!({"plain": localized("plain")})).await;
    seen_by(&["normalized", "rendered", "localized"], "Query.plain");
    let all = ["create", "normalized", "rendered", "localized"];
    runner.assert_data("{ description { localized } }", json!({"description": localized("hello")})).await;
    seen_by(&all, "Query.description");
    let expected = json!({"page": {"highlights": [{"title": localized("hello")}]}});
    runner.assert_data("{ page { highlights { title { localized } } } }", expected).await;
    seen_by(&all, "pages:Page.highlights");
}

#[tokio::test]
async fn references_that_lead_in_a_circle_are_errors() {
    let sdl = "type Thing { x: Int y: Int }
        extend type Query { own: Thing first: Thing second: Thing into: Thing good: Thing }";
    let good = Resolver::new(|call| async move { Ok(call.new_object("Thing", json!({"x": 1}))) });
    let y = Resolver::new(|call| async move { Ok(json!(call.object.int("x")?)) }).object(required("Thing", "x"));
    let module = module(sdl).field("Query.own", refer("Thing", "own")).field("Query.good", good);
    let module = module.field("Query.first", refer("Thing", "second")).field("Query.second", refer("Thing", "first"));
    let runner = module.field("Query.into", refer("Thing", "first")).field("Thing.y", y).engine();
    for field in ["own", "first", "into"] {
        let result = runner.run(&format!("{{ {field} {{ x y }} good {{ x }} }}")).await;
        let errors = errors(&result);
        let [error] = &errors[..] else { panic!("{errors:?}") };
        assert!(error.starts_with(&format!("/{field}: ")) && error.contains("leads to itself"), "{error}");
    }
}

/// What the root field behind the reference requires leads to the same reference again. Nobody looks for such circles,
/// so the request ends with its time.
#[tokio::test]
async fn references_to_fields_that_require_themselves_end_with_the_request() {
    let sdl = "type Thing { x: Int }
        extend type Query { own: Thing real: Thing first: Thing realFirst: Thing second: Thing realSecond: Thing }";
    let needs = |field: &'static str, of_object: bool| {
        let thing = Resolver::new(move |call| async move {
            let query = if of_object { &call.object } else { &call.query };
            let x = child(query, field)?.int("x")?;
            Ok(call.new_object("Thing", json!({ "x": x })))
        });
        let required = required("Query", &format!("{field} {{ x }}"));
        if of_object {
            thing.object(required)
        } else {
            thing.query(required)
        }
    };
    for of_object in [false, true] {
        let runner = module(sdl)
            .field("Query.own", refer("Thing", "real"))
            .field("Query.real", needs("own", of_object))
            .field("Query.first", refer("Thing", "realFirst"))
            .field("Query.realFirst", needs("second", of_object))
            .field("Query.second", refer("Thing", "realSecond"))
            .field("Query.realSecond", needs("first", of_object))
            .short_timeout()
            .engine();
        for query in ["{ own { x } }", "{ real { x } }", "{ first { x } }", "{ first { x } second { x } }"] {
            assert!(is_too_long(&runner.run(query).await), "{query}");
        }
    }
}

/// The check of each user reads the boss, and the boss is a reference to a user.
#[tokio::test]
async fn checks_that_need_each_other_through_references_end_with_the_request() {
    let sdl = "type User { name: String bossId: Int boss: User }
        extend type Query { me(id: Int): User user(id: Int): User }";
    // The first two are the boss of each other, the third one is their own boss, and the last one has none.
    let user = Resolver::new(|call| async move {
        let id = call.args.int("id")?;
        let boss = [2, 1, 3, 5].get(id as usize - 1);
        Ok(call.new_object("User", json!({"name": format!("user {id}"), "bossId": boss})))
    });
    let boss = Resolver::new(|call| async move {
        Ok(match call.object.get("bossId")? {
            EngineValue::Null => EngineValue::Null,
            _ => call.root_field("User", "user", json!({"id": call.object.int("bossId")?})),
        })
    });
    let me = Resolver::new(|call| async move { Ok(call.root_field("User", "user", call.args.clone().into())) });
    let checker = Checker::new(|_, data| data["user"].get("boss").map(|_| ()));
    let module = module(sdl)
        .field("Query.me", me)
        .field("Query.user", user)
        .field("User.boss", boss.object(required("User", "bossId")))
        .type_checker("User", checker.requiring("user", required("User", "boss { name }")));
    let queries = [
        "me(id: $id) { name }",
        "me(id: $id) { name boss { name } }",
        "a: me(id: $id) { name } b: user(id: $id) { name } c: me(id: 1) { name }",
    ];
    let runner = module.clone().short_timeout().engine();
    for (id, query) in (1..=3).flat_map(|id| queries.map(|query| (id, query))) {
        let result = runner.run_with(&format!("query($id: Int) {{ {query} }}"), json!({ "id": id })).await;
        assert!(is_too_long(&result), "{id} {query} {result:?}");
    }
    module.engine().assert_data("{ me(id: 4) { name } }", json!({"me": {"name": "user 4"}})).await;
}

/// The check reads the viewer, who is the user that is checked, and somebody asked for the viewer before.
#[tokio::test]
async fn a_check_that_needs_a_field_with_the_checked_object_ends_with_the_request() {
    let user_of = |data: &SyncData| match data.get("page") {
        Ok(page) => child(data, "page")?.get("viewer").map(|_| drop(page)),
        Err(_) => data.get("user").map(|_| ()),
    };
    for requires in ["user: viewer { name }", "user: all { name }", "page { viewer { name } }"] {
        let sdl = "type User { name: String } type Page { viewer: User }
            extend type Query { viewer: User all: [User] user: User page: Page }";
        let all = Resolver::new(|call| async move { Ok(vec![call.root_field("User", "user", json!({}))]) });
        let runner = module(sdl)
            .object("Query.page", json!({}))
            .object("Query.user", json!({"name": "Ada"}))
            .field("Page.viewer", refer("User", "viewer"))
            .field("Query.viewer", refer("User", "user"))
            .field("Query.all", all)
            .type_checker(
                "User",
                Checker::new(move |_, data| user_of(&data["query"])).requiring("query", required("Query", requires)),
            )
            .short_timeout()
            .engine();
        for query in
            ["{ viewer { name } }", "{ all { name } }", "{ page { viewer { name } } viewer { name } all { name } }"]
        {
            assert!(is_too_long(&runner.run(query).await), "{requires} {query}");
        }
    }
}

#[tokio::test]
async fn the_check_of_a_leaf_can_need_a_reference() {
    let runner = module("type User { name: String age: Int } extend type Query { me: User viewer: User user: User }")
        .object("Query.me", json!({"age": 36}))
        .object("Query.user", json!({"name": "Ada"}))
        .field("Query.viewer", refer("User", "user"))
        .checker("User.age", Checker::allowing().requiring("query", required("Query", "viewer { name }")))
        .engine();
    runner.assert_data("{ me { age } }", json!({"me": {"age": 36}})).await;
}
