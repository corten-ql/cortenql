//! Selections that a resolver executes through its context.
//! Kotlin: `ResolveSelectionSetContract`, `SubquerySchemaContract`.
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use serde_json::json;

use super::harness::*;

#[tokio::test]
async fn resolved_selections_are_read_without_waiting() {
    let sdl = "extend type Query { name: String age: Int person: Person container: Container }
        extend type Mutation { doSomething: String }
        type Person { name: String age: Int }
        type Container { scalars: String selections: String nested: String mutation: String }";
    let scalars = Resolver::new(|call| async move {
        let data = call.run_query("name age", json!({})).await?;
        assert!(data.get_or_null("name")?.to_json().is_some());
        Ok(json!(format!("name={}, age={}", data.text("name")?, data.int("age")?)))
    });
    let selections = Resolver::new(|call| async move {
        let data = call.run_query("name age", json!({})).await?;
        let mut selections: Vec<_> = data.get_selections()?.into_iter().collect();
        selections.sort();
        Ok(json!(selections.join(",")))
    });
    let nested = Resolver::new(|call| async move {
        let person = child(&call.run_query("person { name age }", json!({})).await?, "person")?;
        Ok(json!(format!("name={}, age={}", person.text("name")?, person.int("age")?)))
    });
    let mutation =
        Resolver::new(|call| async move { call.run_mutation("doSomething", json!({})).await?.json("doSomething") });
    let runner = module(sdl)
        .value("Query.name", json!("Alice"))
        .value("Query.age", json!(30))
        .object("Query.person", json!({"name": "Dave", "age": 40}))
        .object("Query.container", json!({}))
        .value("Mutation.doSomething", json!("done"))
        .field("Container.scalars", scalars)
        .field("Container.selections", selections)
        .field("Container.nested", nested)
        .field("Container.mutation", mutation)
        .engine();
    let expected = json!({"container": {
        "scalars": "name=Alice, age=30", "selections": "age,name", "nested": "name=Dave, age=40", "mutation": "done",
    }});
    runner.assert_data("{ container { scalars selections nested mutation } }", expected).await;
}

#[tokio::test]
async fn subqueries_use_the_full_schema() {
    let full = "extend type Query { publicField: String internalField: String container: Container }
        extend type Mutation { publicMutation: Int internalMutation: Int }
        type Container { derivedFromInternal: String triggerInternalMutation: Int }";
    let scoped = "extend type Query { publicField: String container: Container }
        extend type Mutation { publicMutation: Int }
        type Container { derivedFromInternal: String triggerInternalMutation: Int }";
    let calls = Arc::new(AtomicI64::new(0));
    let counter = calls.clone();
    let internal_mutation = Resolver::new(move |_| {
        let count = counter.fetch_add(1, Ordering::SeqCst) + 1;
        async move { Ok(json!(count)) }
    });
    let derived = Resolver::new(|call| async move {
        let internal = call.run_query("internalField", json!({})).await?.text("internalField")?;
        Ok(json!(format!("derived: {internal}")))
    });
    let trigger = Resolver::new(|call| async move {
        call.run_mutation("internalMutation", json!({})).await?.json("internalMutation")
    });
    let runner = module(full)
        .value("Query.publicField", json!("public value"))
        .value("Query.internalField", json!("internal value"))
        .value("Mutation.publicMutation", json!(0))
        .object("Query.container", json!({}))
        .field("Mutation.internalMutation", internal_mutation)
        .field("Container.derivedFromInternal", derived)
        .field("Container.triggerInternalMutation", trigger)
        .engine_for(schema(scoped));
    let expected = json!({"container": {
        "derivedFromInternal": "derived: internal value", "triggerInternalMutation": 1,
    }});
    runner.assert_data("{ container { derivedFromInternal triggerInternalMutation } }", expected).await;
    assert_eq!(1, calls.load(Ordering::SeqCst));
    let result = runner.run("{ internalField }").await;
    assert_eq!(1, result.errors.len(), "the client must not see the field: {:?}", errors(&result));
}

#[tokio::test]
async fn a_client_does_not_learn_the_name_of_a_hidden_input_field() {
    let runner =
        module("extend type Query { f(i: In): Int } input In { inner: Inner } input Inner { secret: Int! b: Int! }")
            .value("Query.f", json!(1))
            .engine_for(schema(
                "extend type Query { f(i: In): Int } input In { inner: Inner } input Inner { b: Int! }",
            ));
    let variables = [json!({"i": {"inner": {"b": 1}}}), json!({"i": {"inner": {}}})];
    let hidden = "has a required field that is not in this schema";
    for (variables, expected) in variables.into_iter().zip([hidden, "Field 'b' has coerced Null value"]) {
        let result = runner.run_with("query($i: In) { f(i: $i) }", variables).await;
        assert!(errors(&result)[0].contains(expected), "{:?}", errors(&result));
    }
    let result = runner.run("{ f(i: { inner: { b: 1 } }) }").await;
    assert!(errors(&result)[0].contains(hidden), "{:?}", errors(&result));
}
