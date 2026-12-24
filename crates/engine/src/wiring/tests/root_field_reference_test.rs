// Ported from RootFieldReferenceResolutionContract.kt
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value as JsonValue};

use super::harness::*;
use crate::api::caller::Caller;
use crate::api::engine_value::EngineValue;
use crate::api::resolved_engine_object_data::EngineObjectDataBuilder;
use crate::runtime::object_data::lazy::as_object_data;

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

/// The callers that the resolvers saw, by the name of the resolver.
type Callers = Arc<Mutex<BTreeMap<&'static str, Vec<Option<String>>>>>;
fn note(callers: &Callers, name: &'static str, call: &Call) {
    let show = |caller: &Caller| {
        let module = caller.module_name.as_ref().map(|module| format!("{module}:")).unwrap_or_default();
        format!("{module}{}.{}", caller.type_name, caller.field_name.as_deref().unwrap_or("-"))
    };
    let caller = call.context.field_scope().caller.as_ref().map(show);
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
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().all(|error| error.contains("leads to itself")), "{errors:?}");
    }
}
