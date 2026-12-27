//! What a selective resolver is told: everything that is needed of its object, before its only call.
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::harness::*;
use super::selective_helpers::*;
use crate::api::variables_resolver::ResolveContext;
use cortenql_graphql::validation::MAX_SELECTION_DEPTH;

/// What the calls of a resolver were told, one text for each call.
type Told = Arc<Mutex<Vec<String>>>;

/// The selections as the client could have written them.
fn text(selections: &Selections) -> String {
    let text = selections.print_as_field_set().unwrap();
    let words: Vec<_> = text.split_whitespace().collect();
    let words = words.strip_prefix(&["...", "on", selections.type_name(), "{"]).unwrap();
    words.strip_suffix(&["}"]).unwrap().join(" ")
}

/// A selective resolver that gives those of the fields that it is told about.
fn giving_told(type_name: &'static str, fields: serde_json::Value) -> (Resolver, Told) {
    let told = Told::default();
    let calls = told.clone();
    let resolver = Resolver::new(move |call| {
        let selections = call.selections.as_ref().unwrap();
        calls.lock().unwrap().push(text(selections));
        let fields = pick(selections, type_name, fields.clone());
        std::future::ready(Ok(call.new_object(type_name, fields)))
    });
    (resolver.selective(), told)
}
fn assert_told(told: &Told, expected: &[&str]) {
    assert_eq!(expected, *told.lock().unwrap());
    told.lock().unwrap().clear();
}

#[tokio::test]
async fn resolvers_and_checkers_below_the_object() {
    let sdl = "extend type Query { user: User }
        type User { first: String, last: String, full: String, secret: String, level: Int, team: Team }
        type Team { name: String, label: String, isOpen: Boolean }";
    let team = json!({ "name": "blue", "isOpen": true });
    let (user, told) =
        giving_told("User", json!({ "first": "Ada", "last": "L", "secret": "s", "level": 3, "team": team }));
    let full = Resolver::new(|call| async move { call.object.json("first") });
    let label = Resolver::new(|call| async move { call.object.json("name") });
    let is_open = Checker::new(|_, data| data["team"].json("isOpen").map(|_| ()));
    let engine = module(sdl)
        .field("Query.user", user)
        .field("User.full", full.object(required("User", "first last")))
        .field("Team.label", label.object(required("Team", "name")))
        .checker(
            "User.secret",
            Checker::new(|_, data| data["user"].int("level").map(|_| ())).requiring("user", required("User", "level")),
        )
        .type_checker("Team", is_open.requiring("team", required("Team", "isOpen")))
        .engine();

    // Without required selections the resolver gets what the client wrote.
    engine.assert_data("{ user { first } }", json!({ "user": { "first": "Ada" } })).await;
    assert_told(&told, &["first"]);
    engine.assert_data("{ user { full } }", json!({ "user": { "full": "Ada" } })).await;
    assert_told(&told, &["full first last"]);
    engine.assert_data("{ user { secret } }", json!({ "user": { "secret": "s" } })).await;
    assert_told(&told, &["secret level"]);
    engine.assert_data("{ user { team { label } } }", json!({ "user": { "team": { "label": "blue" } } })).await;
    assert_told(&told, &["team { label isOpen name }"]);
    // What is skipped requires nothing.
    let query = "query ($no: Boolean! = false) { user { first full @include(if: $no) } }";
    engine.assert_data(query, json!({ "user": { "first": "Ada" } })).await;
    assert_told(&told, &["first"]);
}

#[tokio::test]
async fn resolvers_next_to_the_object_and_far_away() {
    let sdl = "extend type Query { user: User, greeting: String, posts: [Post] }
        type User { name: String, email: String, age: Int }
        type Post { title: String, isMine: String }";
    let (user, told) = giving_told("User", json!({ "name": "Ada", "email": "a@b", "age": 36 }));
    let greeting = Resolver::new(|call| async move { child(&call.object, "user")?.json("name") });
    let is_mine = Resolver::new(|call| async move { child(&call.query, "user")?.json("email") });
    let engine = module(sdl)
        .field("Query.user", user)
        .field("Query.greeting", greeting.object(required("Query", "user { name }")))
        .field(
            "Query.posts",
            Resolver::new(|call| async move { Ok(vec![call.new_object("Post", json!({ "title": "t" })); 2]) }),
        )
        .field("Post.isMine", is_mine.query(required("Query", "user { email }")))
        .engine();
    let expected =
        json!({ "user": { "age": 36 }, "greeting": "Ada", "posts": [{ "isMine": "a@b" }, { "isMine": "a@b" }] });
    engine.assert_data("{ user { age } greeting posts { isMine } }", expected).await;
    assert_told(&told, &["age name email"]);
    // An alias has a result of its own, which nobody else reads.
    engine.assert_data("{ mine: user { age } greeting }", json!({ "mine": { "age": 36 }, "greeting": "Ada" })).await;
    let mut calls = std::mem::take(&mut *told.lock().unwrap());
    calls.sort();
    assert_eq!(vec!["age", "name"], calls);
}

#[tokio::test]
async fn parent_fields_need_something_of_the_object_around() {
    let sdl = "extend type Query { user: User }
        type User { name: String, post: Post }
        type Post { author: User @parent, title: String, by: String }";
    let (user, told) = giving_told("User", json!({ "name": "Ada", "post": { "title": "t" } }));
    let by = Resolver::new(|call| async move { child(&call.object, "author")?.json("name") });
    let engine =
        module(sdl).field("Query.user", user).field("Post.by", by.object(required("Post", "author { name }"))).engine();
    engine.assert_data("{ user { post { by } } }", json!({ "user": { "post": { "by": "Ada" } } })).await;
    assert_told(&told, &["post { by } name"]);
}

#[tokio::test]
async fn arguments_that_depend_on_data_below_a_required_field() {
    let sdl = "extend type Query { user: User }
        type User { language: String, intro: String, secret: String, team: Team }
        type Team { size: Int, label(language: String): String }";
    let fields = json!({ "language": "nl", "secret": "s", "team": { "size": 3 } });
    let (user, told) = giving_told("User", fields);
    let needed = || {
        let needed = required("User", "team { size label(language: $l) }");
        needed.variables_from(&["l"], required("User", "language"), |context| {
            Ok(json!({ "l": context.object_data.json("language")? }))
        })
    };
    let intro =
        Resolver::new(|call| async move { child(&call.object, "team")?.json("size").map(|it| json!(it.to_string())) });
    let secret = Checker::new(|_, data| child(&data["user"], "team")?.int("size").map(|_| ()));
    let engine = module(sdl)
        .field("Query.user", user)
        .field("User.intro", intro.object(needed()))
        .field("Team.label", Resolver::new(|_| async { Ok(json!("blauw")) }))
        .checker("User.secret", secret.requiring("user", needed()))
        .engine();

    engine.assert_data("{ user { intro } }", json!({ "user": { "intro": "3" } })).await;
    assert_told(&told, &["intro team { size } language"]);
    engine.assert_data("{ user { secret } }", json!({ "user": { "secret": "s" } })).await;
    assert_told(&told, &["secret team { size } language"]);
}

/// The type of the node is only known with the node, so each resolver gets the fields of its type.
#[tokio::test]
async fn nodes_behind_an_interface() {
    let sdl = "extend type Query { all: [Named] }
        interface Named { label: String }
        type Cat implements Named & Node { id: ID!, label: String, name: String, lives: Int }
        type Dog implements Named & Node { id: ID!, label: String, title: String }";
    let told = Told::default();
    let node = |type_name: &'static str, fields: serde_json::Value| {
        let told = told.clone();
        selective_node(type_name, move |_, selections| {
            let of_type = selections.selection_set_for_type(type_name)?;
            let names: Vec<_> = of_type.selections().into_iter().map(|field| field.field_name).collect();
            told.lock().unwrap().push(format!("{type_name}: {}", names.join(" ")));
            Ok(pick(selections, type_name, fields.clone()))
        })
    };
    let read = |field: &'static str| Resolver::new(move |call| async move { call.object.json(field) });
    let engine = module(sdl)
        .field("Query.all", Resolver::new(|call| async move { Ok(vec![call.node("Cat", "1"), call.node("Dog", "2")]) }))
        .field("Cat.label", read("name").object(required("Cat", "name")))
        .field("Dog.label", read("title").object(required("Dog", "title")))
        .node("Cat", node("Cat", json!({ "name": "Tom", "lives": 9 })))
        .node("Dog", node("Dog", json!({ "title": "Rex" })))
        .engine();
    let expected = json!({ "all": [{ "label": "Tom" }, { "label": "Rex" }] });
    engine.assert_data("{ all { label } }", expected).await;
    let mut calls = std::mem::take(&mut *told.lock().unwrap());
    calls.sort();
    assert_eq!(vec!["Cat: label name", "Dog: label title"], calls);
}

/// A checker can read the type that it checks, for example of a friend. What it reads is not checked, so this ends.
#[tokio::test]
async fn checker_that_reads_its_own_type() {
    let sdl = "extend type Query { user: User } type User { name: String, friend: User, level: Int }";
    let (user, told) = giving_told("User", json!({ "name": "Ada", "friend": { "level": 2 } }));
    let checker = Checker::new(|_, data| child(&data["user"], "friend")?.int("level").map(|_| ()));
    let engine = module(sdl)
        .field("Query.user", user)
        .type_checker("User", checker.requiring("user", required("User", "friend { level }")))
        .engine();
    engine.assert_data("{ user { name } }", json!({ "user": { "name": "Ada" } })).await;
    assert_told(&told, &["name friend { level }"]);
}

/// The query of a resolver has results of its own, and so has what its fields need.
#[tokio::test]
async fn queries_of_resolvers() {
    let sdl = "extend type Query { user: User, both: String } type User { first: String, full: String, age: Int }";
    let (user, told) = giving_told("User", json!({ "first": "Ada", "age": 36 }));
    let full = Resolver::new(|call| async move { call.object.json("first") });
    let both =
        Resolver::new(
            |call| async move { child(&call.run_query("user { full }", json!({})).await?, "user")?.json("full") },
        );
    let engine = module(sdl)
        .field("Query.user", user)
        .field("User.full", full.object(required("User", "first")))
        .field("Query.both", both)
        .engine();
    engine.assert_data("{ user { age } both }", json!({ "user": { "age": 36 }, "both": "Ada" })).await;
    let mut calls = std::mem::take(&mut *told.lock().unwrap());
    calls.sort();
    assert_eq!(vec!["age", "full first"], calls);
}

#[tokio::test]
async fn a_root_field_behind_a_reference() {
    let sdl = "extend type Query { mine: User, all: [User], user: User, alias: User, summary: Int, isOpen: Boolean }
        type User { name: String, level: Int, hidden: Boolean }";
    let refer = |path| Resolver::new(move |call| std::future::ready(Ok(call.root_field("User", path, json!({})))));
    let (user, told) = giving_told("User", json!({ "name": "Ada", "level": 3, "hidden": true }));
    let all = |call: Call| async move { Ok(vec![call.root_field("User", "user", json!({}))]) };
    let summary = Resolver::new(|call| async move { child(&call.object, "mine")?.json("level") });
    let is_visible = Checker::new(|_, data| match child(&data["query"], "mine")?.json("hidden")? == json!(true) {
        true => Err(failure("hidden")),
        false => Ok(()),
    });
    let engine = module(sdl)
        // Reading null in place of a missing field must not open a check.
        .config(|config| config.missing_field_errors_enabled = false)
        .field("Query.user", user)
        .field("Query.alias", refer("user"))
        .field("Query.mine", refer("alias"))
        .field("Query.all", Resolver::new(all))
        .field("Query.summary", summary.object(required("Query", "mine { level }")))
        .value("Query.isOpen", json!(true))
        .checker("Query.isOpen", is_visible.requiring("query", required("Query", "mine { hidden }")))
        .type_checker("User", Checker::allowing().requiring("user", required("User", "level")))
        .engine();

    engine.assert_data("{ all { name } }", json!({ "all": [{ "name": "Ada" }] })).await;
    assert_told(&told, &["name level"]);
    engine.assert_data("{ mine { name } summary }", json!({ "mine": { "name": "Ada" }, "summary": 3 })).await;
    assert_told(&told, &["name level"]);
    let expected = json!({ "mine": { "name": "Ada" }, "isOpen": null });
    assert_fails(&engine, "{ mine { name } isOpen }", expected, "/isOpen", "hidden").await;
    assert_told(&told, &["name level hidden"]);
}

#[tokio::test]
async fn types_whose_fields_have_the_same_name() {
    let sdl = "extend type Query { mine: Shelf, shelf: Shelf }
        type Shelf { item: Item }
        interface Item { label: String }
        type Book implements Item { label: String, detail: Boolean, by: Author }
        type Film implements Item { label: String, detail: Detail, by: Studio }
        type Detail { text: String }
        type Author { name: String }
        type Studio { city: String }";
    for is_selective in [false, true] {
        let shelf = Resolver::new(|call| async move {
            let book = json!({ "__typename": "Book", "detail": true, "by": { "name": "Ada" } });
            Ok(call.new_object("Shelf", json!({ "item": book })))
        });
        let label = |by| Resolver::new(move |call| async move { child(&call.object, "by")?.json(by) });
        let engine = module(sdl)
            .field("Query.mine", Resolver::new(|call| async move { Ok(call.root_field("Shelf", "shelf", json!({}))) }))
            .field("Query.shelf", if is_selective { shelf.selective() } else { shelf })
            .field("Book.label", label("name").object(required("Book", "detail by { name }")))
            .field("Film.label", label("city").object(required("Film", "detail { text } by { city }")))
            .engine();
        let expected = json!({ "mine": { "item": { "label": "Ada" } } });
        engine.assert_data("{ mine { item { label } } }", expected).await;
    }
}

/// Each level selects `next` on two types. Written out for each of them, that would be a million fields.
#[tokio::test]
async fn the_same_field_on_two_types_at_every_level() {
    let sdl = "extend type Query { a: A }
        interface I { next: I, name: String }
        interface J { next: I }
        type A implements I & J { next: I, name: String, full: String }";
    let engine = |a: Resolver| {
        let full = Resolver::new(|call| async move { call.object.json("name") });
        module(sdl).field("Query.a", a).field("A.full", full.object(required("A", "name"))).engine()
    };
    let query = |levels, other: &str| {
        let nest = |below, _| format!("next {{ {below} }} ... on {other} {{ next {{ name }} }}");
        format!("{{ a {{ full {} }} }}", (0..levels).fold("name".to_owned(), nest))
    };
    let fields = json!({ "name": "Ada", "next": null });
    let (a, told) = giving_told("A", fields.clone());
    let with_a = engine(a);
    // `I` has the field too, so that `A` needs nothing of its own.
    let ada = json!({ "full": "Ada", "next": null });
    with_a.assert_data(&query(2, "A"), json!({ "a": ada.clone() })).await;
    assert_told(&told, &["full next { next { name } name } name"]);
    with_a.assert_data(&query(20, "A"), json!({ "a": ada })).await;
    // An object with `J` need not have `I`, so both are needed.
    let (a, _) = giving_told("A", fields);
    let result = engine(a).run(&query(20, "J")).await;
    let message = "/a: IllegalStateException: More than 50000 fields are needed below a selective resolver";
    assert_eq!(vec![message], errors(&result));
}

/// A type can have another default than its interface, and a variable from that argument decides what is required.
#[tokio::test]
async fn defaults_of_arguments_that_depend_on_the_type() {
    let sdl = "extend type Query { item: Priced }
        interface Priced { price(withTax: Boolean! = false): Int }
        type Book implements Priced { amount: Int, tax: Int, price(withTax: Boolean! = true): Int }";
    let (item, told) = giving_told("Book", json!({ "amount": 100, "tax": 7 }));
    let price = Resolver::new(|call| async move { Ok(json!(call.object.int("amount")? + call.object.int("tax")?)) });
    let needed = required("Book", "amount tax @include(if: $t)").argument("t", "withTax");
    let engine = module(sdl).field("Query.item", item).field("Book.price", price.object(needed)).engine();
    engine.assert_data("{ item { price } }", json!({ "item": { "price": 107 } })).await;
    assert_told(&told, &["price } ... on Book { amount tax"]);

    // The same for what it needs of the query.
    let sdl = "extend type Query { item: Priced rates: Rates } type Rates { base: Int, tax: Int }
        interface Priced { price(withTax: Boolean! = false): Int }
        type Book implements Priced { price(withTax: Boolean! = true): Int }";
    let (rates, told) = giving_told("Rates", json!({ "base": 100, "tax": 7 }));
    let price = Resolver::new(|call| async move {
        let rates = child(&call.query, "rates")?;
        Ok(json!(rates.int("base")? + rates.int("tax")?))
    });
    let needed = required("Query", "rates { base tax @include(if: $t) }").argument("t", "withTax");
    let module = module(sdl).field("Query.rates", rates).object("Query.item", json!({ "__typename": "Book" }));
    let engine = module.field("Book.price", price.query(needed)).engine();
    engine.assert_data("{ item { price } }", json!({ "item": { "price": 107 } })).await;
    assert_told(&told, &["base tax"]);
}

/// The same required selections include other fields if their variables have other values.
#[tokio::test]
async fn conditions_that_differ_between_the_uses_of_a_field() {
    let sdl = "extend type Query { me: User, page(strict: Boolean!): String, posts: [Post] }
        type User { name: String, isBlocked: Boolean }
        type Post { strict: Boolean, isBlocked: Boolean }";
    let (me, told) = giving_told("User", json!({ "name": "Ada", "isBlocked": true }));
    let needed = || required("Query", "me { name isBlocked @include(if: $strict) }");
    let is_open = Checker::new(|_, data| match child(&data["query"], "me")?.json("isBlocked")? {
        serde_json::Value::Bool(true) => Err(failure("blocked")),
        _ => Ok(()),
    });
    let strict = |context: &ResolveContext| Ok(json!({ "strict": context.object_data.json("strict")? }));
    let is_blocked = Resolver::new(|call| async move { child(&call.query, "me")?.json("isBlocked") });
    let engine = module(sdl)
        .field("Query.me", me)
        .value("Query.page", json!("text"))
        .checker("Query.page", is_open.requiring("query", needed().argument("strict", "strict")))
        .field(
            "Query.posts",
            Resolver::new(|call| async move {
                Ok([false, true].map(|strict| call.new_object("Post", json!({ "strict": strict }))).to_vec())
            }),
        )
        .field(
            "Post.isBlocked",
            is_blocked.query(needed().variables_from(&["strict"], required("Post", "strict"), strict)),
        )
        .engine();
    let result = engine.run("{ open: page(strict: false) page(strict: true) }").await;
    assert_eq!(json!({ "open": "text", "page": null }), data(&result));
    assert_told(&told, &["name isBlocked"]);
    let expected = json!({ "posts": [{ "isBlocked": null }, { "isBlocked": true }] });
    engine.assert_data("{ posts { isBlocked } }", expected).await;
    assert_told(&told, &["name isBlocked"]);
}

/// The client does not know what others require. Whoever builds the object by the names in the selections could only
/// give one of the two fields.
#[tokio::test]
async fn an_alias_of_the_client_that_is_the_name_of_a_required_field() {
    let sdl = "extend type Query { user: User }
        type User { name: String, email: String, label: String }";
    let label = Resolver::new(|call| async move { call.object.json("name") });
    let (user, told) = giving_told("User", json!({}));
    let engine =
        module(sdl).field("Query.user", user).field("User.label", label.object(required("User", "name"))).engine();
    engine.run("{ user { name: email label } }").await;
    assert_told(&told, &["name: email label name_2: name"]);
    // Here the client uses the new name too.
    engine.run("{ user { name: email name_2: email label } }").await;
    assert_told(&told, &["name: email name_2: email label name_3: name"]);
}

/// An object that the resolver gives itself has no resolver of its own, however deep it is.
#[tokio::test]
async fn as_deep_as_a_query_can_be() {
    let sdl = "extend type Query { a: A } type A { next: A, name: String, full: String }";
    // Validation counts the field `a`, and the fields of the last object.
    let levels = MAX_SELECTION_DEPTH - 2;
    let nest = |last: serde_json::Value| (0..levels).fold(last, |below, _| json!({ "next": below }));
    let (a, _) = giving_told("A", nest(json!({ "name": "Ada" })));
    let full = Resolver::new(|call| async move { call.object.json("name") });
    let engine = module(sdl).field("Query.a", a).field("A.full", full.object(required("A", "name"))).engine();
    let query = |last: &str| format!("{{ a {{ {}{last}{} }} }}", "next { ".repeat(levels), " }".repeat(levels));
    engine.assert_data(&query("full"), json!({ "a": nest(json!({ "full": "Ada" })) })).await;
}

/// If the client leaves the variable out, the type of the object decides about the default, not the interface.
#[tokio::test]
async fn a_variable_without_a_value_leaves_the_default_of_the_type() {
    let sdl = "extend type Query { item: Priced }
        interface Priced { price(withTax: Boolean = false): Int, label: String }
        type Book implements Priced { price(withTax: Boolean = true): Int, label: String, title: String }";
    let told = Told::default();
    let calls = told.clone();
    let item = Resolver::new(move |call| {
        let arguments = call.selections.as_ref().unwrap().arguments_of_selection("Book", "price").unwrap();
        calls.lock().unwrap().push(json!(*arguments.unwrap()).to_string());
        std::future::ready(Ok(call.new_object("Book", json!({ "price": 107, "title": "t" }))))
    });
    let label = Resolver::new(|call| async move { call.object.json("title") });
    let label = label.object(required("Book", "title"));
    let engine = module(sdl).field("Query.item", item.selective()).field("Book.label", label).engine();
    // Only with `label` is something needed that the client did not write.
    for fields in ["price(withTax: $t)", "price(withTax: $t) label"] {
        let query = format!("query ($t: Boolean) {{ item {{ {fields} }} }}");
        for (variables, expected) in [(json!({}), true), (json!({ "t": false }), false)] {
            let result = engine.run_with(&query, variables).await;
            assert!(errors(&result).is_empty(), "{:?}", errors(&result));
            assert_told(&told, &[&json!({ "withTax": expected }).to_string()]);
        }
    }
}
