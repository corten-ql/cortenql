//! Selections that a resolver executes or completes through its context.
//! Kotlin: `CompleteSelectionSetContract`, `ResolveSelectionSetContract`, `SubquerySchemaContract`.
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use serde_json::json;

use super::harness::*;
use crate::api::options::CompleteSelectionSetOptions;

async fn complete(call: &Call, selections: &Required) -> Outcome<serde_json::Value> {
    let selections = selections.build(false, None);
    let options = CompleteSelectionSetOptions::default();
    Ok(data(&call.context.complete_selection_set(&selections, &call.args, options).await?))
}

fn container(fields: &str) -> Module {
    module(&format!("extend type Query {{ container: Container }} type Container {{ {fields} }}"))
        .object("Query.container", json!({}))
}

#[tokio::test]
async fn object_selections_complete() {
    let resolver =
        Resolver::new(
            |call| async move { Ok(json!(complete(&call, &required("Container", "x y")).await?.to_string())) },
        );
    let runner = container("x: Int y: String completedResult: String")
        .value("Container.x", json!(42))
        .value("Container.y", json!("hello"))
        .field("Container.completedResult", resolver.object(required("Container", "x y")))
        .engine();
    let expected = json!({"container": {"completedResult": r#"{"x":42,"y":"hello"}"#}});
    runner.assert_data("{ container { completedResult } }", expected).await;
}

#[tokio::test]
async fn completion_resolves_the_variables_of_its_selections() {
    let resolver = Resolver::new(|call| async move {
        let selections = required("Container", "value @include(if: $includeValue)")
            .variables(&["includeValue"], |_| Ok(json!({"includeValue": true})));
        Ok(complete(&call, &selections).await?["value"].clone())
    });
    let runner = container("value: Int completedResult: Int")
        .value("Container.value", json!(42))
        .field("Container.completedResult", resolver.object(required("Container", "value")))
        .engine();
    runner.assert_data("{ container { completedResult } }", json!({"container": {"completedResult": 42}})).await;
}

#[tokio::test]
async fn variables_of_a_completion_can_need_selections_of_their_own() {
    let resolver = Resolver::new(|call| async move {
        let gate = required("Container", "gate");
        let selections = required("Container", "value @include(if: $includeValue)").variables_async(
            &["includeValue"],
            Some(gate),
            |variables, _| async move {
                let gate = variables.object_data.fetch("gate").await?.to_json();
                Ok(json!({"includeValue": gate}))
            },
        );
        Ok(complete(&call, &selections).await?["value"].clone())
    });
    let runner = container("value: Int gate: Boolean completedResult: Int")
        .value("Container.value", json!(42))
        .value("Container.gate", json!(true))
        .field("Container.completedResult", resolver.object(required("Container", "value gate")))
        .engine();
    runner.assert_data("{ container { completedResult } }", json!({"container": {"completedResult": 42}})).await;
}

#[tokio::test]
async fn query_selections_complete() {
    let sdl = "extend type Query { rootValue: Int name: String container: Container }
        type Container { completedResult: String }";
    let resolver = Resolver::new(|call| async move {
        let result = complete(&call, &required("Query", "rootValue name")).await?;
        Ok(json!(format!("{} {}", result["rootValue"], result["name"])))
    });
    let runner = module(sdl)
        .value("Query.rootValue", json!(42))
        .value("Query.name", json!("Alice"))
        .object("Query.container", json!({}))
        .field("Container.completedResult", resolver.query(required("Query", "rootValue name")))
        .engine();
    let expected = json!({"container": {"completedResult": "42 \"Alice\""}});
    runner.assert_data("{ container { completedResult } }", expected).await;
}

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
