//! What a selective resolver is told: everything that is needed of its object, before its only call.
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;
use serde_json::json;

use super::harness::*;
use super::selective_helpers::*;
use crate::api::variables_resolver::ResolveContext;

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

const PRODUCT: &str = "extend type Query { product: Product }
    type Product { price(currency: String!): Int, label(currency: String! = \"USD\"): Int, home: String }";

/// A product that costs one more for each letter of the currency, if the resolver is told which one.
fn product() -> Resolver {
    Resolver::new(|call| {
        let selections = call.selections.as_ref().unwrap();
        let price = selections.selections().into_iter().find(|field| field.field_name == "price");
        let mut fields = json!({ "home": "EUR" });
        if let Some(price) = price {
            let arguments = selections.arguments_of_selection("Product", &price.selection_name).unwrap().unwrap();
            fields["price"] = json!(if arguments["currency"] == "USD" { 100 } else { 90 });
        }
        std::future::ready(Ok(call.new_object("Product", fields)))
    })
    .selective()
}
fn price_label() -> Resolver {
    Resolver::new(|call| async move { call.object.json("price") })
}

#[tokio::test]
async fn arguments_that_are_known_before_the_call() {
    for label in [
        required("Product", r#"price(currency: "USD")"#),
        required("Product", "price(currency: $c)").argument("c", "currency"),
    ] {
        let engine = module(PRODUCT)
            .field("Query.product", product())
            .field("Product.label", price_label().object(label))
            .engine();
        engine.assert_data("{ product { label } }", json!({ "product": { "label": 100 } })).await;
        let same = r#"query ($c: String!) { product { price(currency: $c) label } }"#;
        let result = engine.run_with(same, json!({ "c": "USD" })).await;
        assert_eq!((json!({ "product": { "price": 100, "label": 100 } }), vec![]), (data(&result), errors(&result)));

        // The object has one price. Before, the label silently had the one in euros.
        let result = engine.run(r#"{ product { price(currency: "EUR") label } }"#).await;
        assert_eq!(json!({ "product": { "price": 90, "label": null } }), data(&result));
        let errors = errors(&result);
        assert!(errors[0].contains("`Product.price` is needed with different arguments"), "{errors:?}");
    }
}

#[tokio::test]
async fn arguments_that_depend_on_data() {
    let label =
        required("Product", "price(currency: $c)").variables_from(&["c"], required("Product", "home"), |context| {
            Ok(json!({ "c": context.object_data.json("home")? }))
        });
    let engine =
        module(PRODUCT).field("Query.product", product()).field("Product.label", price_label().object(label)).engine();
    let result = engine.run("{ product { label } }").await;
    assert_eq!(json!({ "product": { "label": null } }), data(&result));
    let errors = errors(&result);
    assert!(errors[0].contains("A resolver could not read a value that it requires"), "{errors:?}");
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
async fn different_arguments_behind_a_reference_to_a_root_field() {
    let sdl = format!("{PRODUCT} extend type Query {{ best: Product, first: Product }}");
    let refer = |path| Resolver::new(move |call| std::future::ready(Ok(call.root_field("Product", path, json!({})))));
    let engine = module(&sdl)
        .field("Query.product", product())
        .field("Query.first", refer("product"))
        .field("Query.best", refer("first"))
        .engine();
    let query = r#"{ best { usd: price(currency: "USD") } }"#;
    engine.assert_data(query, json!({ "best": { "usd": 100 } })).await;
    let query = r#"{ best { usd: price(currency: "USD") eur: price(currency: "EUR") } }"#;
    let expected = json!({ "best": { "usd": 100, "eur": null } });
    assert_fails(&engine, query, expected, "/best/eur", "different arguments").await;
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

/// An object has one of the types, so each of them can need the field with arguments of its own.
#[tokio::test]
async fn arguments_that_depend_on_the_type() {
    let sdl = "extend type Query { all: [Priced] }
        interface Priced { label: Int price(currency: String! = \"EUR\"): Int }
        type Book implements Priced { label: Int price(currency: String! = \"USD\"): Int }
        type Film implements Priced { label: Int price(currency: String! = \"EUR\"): Int }";
    let all = Resolver::new(|call| async move {
        let selections = call.selections.as_ref().unwrap();
        let price = |type_name: &str| {
            let of_type = selections.selection_set_for_type(type_name)?;
            let name = of_type.selections().into_iter().find(|field| field.field_name == "price").unwrap();
            let arguments = of_type.arguments_of_selection(type_name, &name.selection_name)?.unwrap();
            let price = if arguments["currency"] == "USD" { 100 } else { 90 };
            Ok::<_, Throwable>(call.new_object(type_name, json!({ "price": price })))
        };
        Ok(vec![price("Book")?, price("Film")?])
    });
    let engine = module(sdl)
        .field("Query.all", all.selective())
        .field("Book.label", price_label().object(required("Book", r#"price(currency: "EUR")"#)))
        .field("Film.label", price_label().object(required("Film", r#"price(currency: "USD")"#)))
        .engine();
    engine.assert_data("{ all { label } }", json!({ "all": [{ "label": 90 }, { "label": 100 }] })).await;
    // The operation comes first for books, and does not select the price of films.
    let query = "{ all { ... on Book { price } label } }";
    let result = engine.run(query).await;
    assert_eq!(json!({ "all": [{ "price": 100, "label": null }, { "label": 100 }] }), data(&result));
    for (query, book, film) in [
        (r#"{ all { ... on Book { price(currency: "EUR") } ... on Film { price(currency: "USD") } } }"#, 90, 100),
        ("{ all { price } }", 100, 90),
        (r#"{ all { ... on Film { price(currency: "USD") } ... on Book { price } } }"#, 100, 100),
    ] {
        engine.assert_data(query, json!({ "all": [{ "price": book }, { "price": film }] })).await;
    }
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
