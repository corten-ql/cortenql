//! Kotlin: `SubqueryExecutionContract`.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::Notify;

use super::harness::*;
use crate::runtime::select::create_selections_from_text;

/// `Query.container` with resolvers for these fields, which run subqueries.
fn container(sdl: &str) -> Module {
    module(sdl).object("Query.container", json!({}))
}
fn query_field(selections: &'static str, field: &'static str) -> Resolver {
    Resolver::new(move |call| async move { call.run_query(selections, json!({})).await?.json(field) })
}
fn mutation_field(selections: &'static str, field: &'static str) -> Resolver {
    Resolver::new(move |call| async move { call.run_mutation(selections, json!({})).await?.json(field) })
}
fn counter() -> Resolver {
    let count = Arc::new(AtomicI64::new(0));
    Resolver::new(move |call| {
        let amount = call.args.get("amount").and_then(Value::as_i64).unwrap_or(1);
        let count = count.fetch_add(amount, Ordering::SeqCst) + amount;
        async move { Ok(json!(count)) }
    })
}

#[tokio::test]
async fn a_subquery_reads_fields_of_the_query_type() {
    let sdl = "extend type Query { rootValue: Int firstName: String lastName: String container: Container }
        type Container { doubled: Int fullName: String viaSelections: Int }";
    let doubled =
        Resolver::new(
            |call| async move { Ok(json!(call.run_query("rootValue", json!({})).await?.int("rootValue")? * 2)) },
        );
    let full_name = Resolver::new(|call| async move {
        let names = call.run_query("firstName lastName", json!({})).await?;
        Ok(json!(format!("{} {}", names.text("firstName")?, names.text("lastName")?)))
    });
    let via_selections = Resolver::new(|call| async move { call.query.json("rootValue") });
    let runner = container(sdl)
        .value("Query.rootValue", json!(42))
        .value("Query.firstName", json!("Alice"))
        .value("Query.lastName", json!("Smith"))
        .field("Container.doubled", doubled)
        .field("Container.fullName", full_name)
        .field("Container.viaSelections", via_selections.query(required("Query", "rootValue")))
        .engine();
    let expected = json!({"container": {"doubled": 84, "fullName": "Alice Smith", "viaSelections": 42}});
    runner.assert_data("{ container { doubled fullName viaSelections } }", expected).await;
}

#[tokio::test]
async fn a_subquery_has_arguments_and_its_own_variables() {
    let sdl = "extend type Query { multiply(n: Int!): Int container: Container }
        type Container { literal(input: Int!): Int variable(input: Int!): Int other: Int }";
    let literal = Resolver::new(|call| async move {
        let selections = format!("multiply(n: {})", call.args.int("input")?);
        call.run_query(&selections, json!({})).await?.json("multiply")
    });
    let variable = Resolver::new(|call| async move {
        call.run_query("multiply(n: $myVar)", json!({"myVar": call.args.json("input")?})).await?.json("multiply")
    });
    let other = Resolver::new(|call| async move {
        call.run_query("multiply(n: $myVar)", json!({"myVar": 25})).await?.json("multiply")
    });
    let runner = container(sdl)
        .field("Query.multiply", Resolver::new(|call| async move { Ok(json!(call.args.int("n")? * 2)) }))
        .field("Container.literal", literal)
        .field("Container.variable", variable)
        .field("Container.other", other)
        .engine();
    let expected = json!({"container": {"literal": 42, "variable": 20, "other": 50}});
    runner.assert_data("{ container { literal(input: 21) variable(input: 10) other } }", expected).await;
}

#[tokio::test]
async fn a_submutation_runs_once_per_request() {
    let sdl = "extend type Query { container: Container queryFieldThatMutates: Int }
        extend type Mutation { addToCounter(amount: Int!): Int increment: Int }
        type Container { addAmount(value: Int!): Int trigger: Int }";
    let add = Resolver::new(|call| async move {
        let variables = json!({"amt": call.args.json("value")?});
        call.run_mutation("addToCounter(amount: $amt)", variables).await?.json("addToCounter")
    });
    let runner = container(sdl)
        .field("Mutation.addToCounter", counter())
        .field("Mutation.increment", counter())
        .field("Container.addAmount", add)
        .field("Container.trigger", mutation_field("increment", "increment"))
        .field("Query.queryFieldThatMutates", mutation_field("increment", "increment"))
        .engine();
    runner.assert_data("{ container { addAmount(value: 10) } }", json!({"container": {"addAmount": 10}})).await;
    runner.assert_data("{ container { addAmount(value: 5) } }", json!({"container": {"addAmount": 15}})).await;
    runner.assert_data("{ container { trigger } }", json!({"container": {"trigger": 1}})).await;
    runner.assert_data("{ queryFieldThatMutates }", json!({"queryFieldThatMutates": 2})).await;
}

#[tokio::test]
async fn a_subquery_runs_below_nested_objects() {
    let sdl = "extend type Query { level1: Level1 baseValue: Int }
        type Level1 { level2: Level2 } type Level2 { derivedValue: Int }";
    let derived =
        Resolver::new(
            |call| async move { Ok(json!(call.run_query("baseValue", json!({})).await?.int("baseValue")? * 3)) },
        );
    let runner = module(sdl)
        .value("Query.baseValue", json!(10))
        .object("Query.level1", json!({}))
        .object("Level1.level2", json!({}))
        .field("Level2.derivedValue", derived)
        .engine();
    let expected = json!({"level1": {"level2": {"derivedValue": 30}}});
    runner.assert_data("{ level1 { level2 { derivedValue } } }", expected).await;
}

#[tokio::test]
async fn a_subquery_has_fragments() {
    let sdl = "extend type Query { user(id: ID!): User container: Container }
        type User { id: ID! name: String email: String age: Int }
        type Container { summary(userId: ID!): Summary }
        type Summary { userId: ID! displayName: String contactEmail: String userAge: Int }";
    let user = Resolver::new(|call| async move {
        let id = call.args.text("id")?;
        let age = 20 + id.parse::<i64>().unwrap();
        let (name, email) = (format!("User{id}"), format!("user{id}@example.com"));
        let fields = json!({"id": id, "name": name, "email": email, "age": age});
        Ok(call.new_object("User", fields))
    });
    let summary = Resolver::new(|call| async move {
        let selections = "fragment UserBasicInfo on User { id name }
            fragment UserContactInfo on User { email }
            fragment UserDemographics on User { age }
            fragment Main on Query {
                user(id: $uid) { ...UserBasicInfo ...UserContactInfo ...UserDemographics }
            }";
        let result = call.run_query(selections, json!({"uid": call.args.json("userId")?})).await?;
        let user = child(&result, "user")?;
        let fields = json!({
            "userId": user.json("id")?, "displayName": user.json("name")?,
            "contactEmail": user.json("email")?, "userAge": user.json("age")?,
        });
        Ok(call.new_object("Summary", fields))
    });
    let runner = container(sdl).field("Query.user", user).field("Container.summary", summary).engine();
    let expected = json!({"container": {"summary": {
        "userId": "5", "displayName": "User5", "contactEmail": "user5@example.com", "userAge": 25,
    }}});
    let query = r#"{ container { summary(userId: "5") { userId displayName contactEmail userAge } } }"#;
    runner.assert_data(query, expected).await;
}

#[tokio::test]
async fn a_subquery_ends_if_everything_below_an_object_is_skipped() {
    let sdl = "extend type Query { user: User container: Container }
        type User { name: String friend: User }
        type Container { probe: String }";
    for selections in [
        "user { name @include(if: $named) } __typename",
        "user { name @include(if: $named) }",
        "user { friend { name @include(if: $named) } }",
    ] {
        let probe = Resolver::new(move |call| async move {
            let data = call.run_query(selections, json!({"named": false})).await?;
            let user = child(&data, "user")?;
            Ok(json!(match user.is_present("friend") {
                true => child(&user, "friend")?.json("name")?.to_string(),
                false => user.json("name")?.to_string(),
            }))
        });
        let user = json!({"name": "Ada", "friend": {"name": "Bob"}});
        let runner = container(sdl).object("Query.user", user).field("Container.probe", probe).engine();
        let answer = tokio::time::timeout(Duration::from_secs(10), runner.run("{ container { probe } }")).await;
        let answer = answer.unwrap_or_else(|_| panic!("{selections} does not end"));
        assert_eq!((json!({"container": {"probe": "null"}}), vec![]), (data(&answer), errors(&answer)), "{selections}");
    }
}

#[tokio::test]
async fn failing_subqueries_fail_the_field() {
    let sdl = "extend type Query { failingField: String container: Container }
        extend type Mutation { dummy: Int }
        type User { id: ID name: String }
        type Container { missing: Int failing: String mismatch: Int }";
    let mismatch = Resolver::new(|call| async move {
        let selections =
            create_selections_from_text(call.context.full_schema(), "User", "id name", Default::default())?;
        call.context.resolve_selection_set(&selections, Default::default()).await?;
        Ok(json!(0))
    });
    let failing = Resolver::new(|_| async { Err::<Value, _>(failure("Resolver intentionally failed")) });
    let runner = container(sdl)
        .value("Mutation.dummy", json!(0))
        .field("Query.failingField", failing)
        .field("Container.missing", mutation_field("nonExistentMutation", "nonExistentMutation"))
        .field("Container.failing", query_field("failingField", "failingField"))
        .field("Container.mismatch", mismatch)
        .engine();
    for (field, message) in [
        ("missing", "Failed to build QueryPlan for subquery execution"),
        ("failing", "Resolver intentionally failed"),
        ("mismatch", "Cannot execute selections with type User on schema root type Query"),
    ] {
        let result = runner.run(&format!("{{ container {{ {field} }} }}")).await;
        let found = errors(&result);
        assert_eq!(1, found.len(), "{found:?}");
        assert!(found[0].starts_with(&format!("/container/{field}: ")) && found[0].contains(message), "{found:?}");
    }
}

#[tokio::test]
async fn a_submutation_runs_its_fields_one_after_another() {
    let sdl = "extend type Query { container: Container }
        extend type Mutation { field1: Int field2: Int }
        type Container { sum: Int }";
    let events = Arc::new(Mutex::new(Vec::new()));
    let field = |name: &'static str, value: i64| {
        let events = events.clone();
        Resolver::new(move |_| {
            let events = events.clone();
            async move {
                events.lock().unwrap().push(format!("{name}:start"));
                tokio::time::sleep(Duration::from_millis(20)).await;
                events.lock().unwrap().push(format!("{name}:end"));
                Ok(json!(value))
            }
        })
    };
    let sum = Resolver::new(|call| async move {
        let result = call.run_mutation("field1 field2", json!({})).await?;
        Ok(json!(result.int("field1")? * 10 + result.int("field2")?))
    });
    let runner = container(sdl)
        .field("Mutation.field1", field("field1", 1))
        .field("Mutation.field2", field("field2", 2))
        .field("Container.sum", sum)
        .engine();
    runner.assert_data("{ container { sum } }", json!({"container": {"sum": 12}})).await;
    assert_eq!(vec!["field1:start", "field1:end", "field2:start", "field2:end"], *events.lock().unwrap());
}

/// `q1` ends only after `q2` starts.
#[tokio::test]
async fn a_subquery_of_a_mutation_runs_namespace_fields_at_the_same_time() {
    let sdl = "extend type Query { namespace: QueryNamespace }
        extend type Mutation { triggerQuery: String }
        type QueryNamespace @namespaceType { q1: Int q2: Int }";
    let q2_started = Arc::new(Notify::new());
    let started = q2_started.clone();
    let q1 = Resolver::new(move |_| {
        let started = started.clone();
        async move {
            started.notified().await;
            Ok(json!(1))
        }
    });
    let q2 = Resolver::new(move |_| {
        q2_started.notify_one();
        async { Ok(json!(2)) }
    });
    let trigger = Resolver::new(|call| async move {
        let namespace = child(&call.run_query("namespace { q1 q2 }", json!({})).await?, "namespace")?;
        Ok(json!(format!("{}:{}", namespace.int("q1")?, namespace.int("q2")?)))
    });
    let module = module(sdl).field("QueryNamespace.q1", q1).field("QueryNamespace.q2", q2);
    let runner = module.field("Mutation.triggerQuery", trigger).engine();
    runner.assert_data("mutation { triggerQuery }", json!({"triggerQuery": "1:2"})).await;
}

#[tokio::test]
async fn a_subquery_reaches_a_resolver_that_reads_object_selections() {
    for (selections, key) in [("value", "value"), ("aliased: value", "aliased"), ("value(n: 1)", "value")] {
        let read = Resolver::new(move |call| async move { call.object.json(key) });
        let runner = module("extend type Query { run: Int read: Int value(n: Int = 1): Int }")
            .field("Query.value", Resolver::new(|call| async move { call.args.json("n") }))
            .field("Query.read", read.object(required("Query", selections)))
            .field("Query.run", query_field("read", "read"))
            .engine();
        runner.assert_data("{ run }", json!({"run": 1})).await;
    }
}

/// `Query.probe` and `Mutation.probeMutation` run the selections and give their `result`, which
/// describes the arguments that arrived.
async fn probe(root: &str, selections: &'static str, variables: Value) -> (Value, Vec<String>) {
    fn describe(value: &Value) -> String {
        match value {
            Value::Object(fields) => {
                let fields: BTreeMap<_, _> = fields.iter().collect();
                let field = |(name, value): (&&String, &&Value)| format!("{name}: {}", describe(value));
                let fields: Vec<_> = fields.iter().map(field).collect();
                format!("{{{}}}", fields.join(", "))
            }
            Value::Array(items) => format!("[{}]", items.iter().map(describe).collect::<Vec<_>>().join(", ")),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }
    let sdl = r#"extend type Query {
            probe: String
            marker: String
            seen(
                plain: String
                defaulted: String = "argument default"
                list: [String]
                strict: [String!]
                nested: [[String]]
                filter: Filter
            ): String
            seenRequired(required: String!): String
            seenRequiredDefault(required: String! = "required default"): String
            seenRequiredFilter(filter: RequiredFilter): String
            seenRequiredDefaultFilter(filter: RequiredDefaultFilter): String
        }
        extend type Mutation {
            probeMutation: String
            record(plain: String, defaulted: String = "argument default", list: [String]): String
        }
        input Filter { include: [String!] exclude: [String!] defaulted: String = "field default" }
        input RequiredFilter { required: String! }
        input RequiredDefaultFilter { required: String! = "required field default" }"#;
    let echo = || Resolver::new(|call| async move { Ok(json!(describe(&Value::Object(call.args)))) });
    let mut module = module(sdl).value("Query.marker", json!("marker value")).field("Mutation.record", echo());
    for field in ["seen", "seenRequired", "seenRequiredDefault", "seenRequiredFilter", "seenRequiredDefaultFilter"] {
        module = module.field(&format!("Query.{field}"), echo());
    }
    let field = if root == "Mutation" { "probeMutation" } else { "probe" };
    let type_name = root.to_owned();
    let prober = Resolver::new(move |call| {
        let (type_name, variables) = (type_name.clone(), variables.clone());
        async move { execute_selections(&call.context, &type_name, selections, variables).await?.json("result") }
    });
    let runner = module.field(&format!("{root}.{field}"), prober).engine();
    let result = runner.run(&format!("{} {{ {field} }}", root.to_lowercase())).await;
    (data(&result)[field].clone(), errors(&result))
}

#[tokio::test]
async fn arguments_and_input_fields_without_a_variable_value_are_left_out() {
    for (selections, variables, received) in [
        (
            "result: seen(plain: $omitted, list: $supplied)",
            json!({"supplied": ["kept"]}),
            "{defaulted: argument default, list: [kept]}",
        ),
        (
            "result: seen(plain: $explicitNull)",
            json!({"explicitNull": null}),
            "{defaulted: argument default, plain: null}",
        ),
        (
            "result: seen(defaulted: $omitted, plain: $supplied)",
            json!({"supplied": "kept"}),
            "{defaulted: argument default, plain: kept}",
        ),
        ("result: seenRequiredDefault(required: $omitted)", json!({}), "{required: required default}"),
        (
            "result: seen(filter: $omitted, plain: $supplied)",
            json!({"supplied": "kept"}),
            "{defaulted: argument default, plain: kept}",
        ),
        (
            "result: seen(filter: {include: $omittedInclude, exclude: $omittedExclude})",
            json!({}),
            "{defaulted: argument default, filter: {defaulted: field default}}",
        ),
        (
            "result: seen(filter: {include: $supplied, exclude: $omitted})",
            json!({"supplied": ["A"]}),
            "{defaulted: argument default, filter: {defaulted: field default, include: [A]}}",
        ),
        (
            "result: seen(filter: {defaulted: $omitted})",
            json!({}),
            "{defaulted: argument default, filter: {defaulted: field default}}",
        ),
        (r#"result: seen(list: ["x", $omitted])"#, json!({}), "{defaulted: argument default, list: [x, null]}"),
        ("result: seen(nested: [[$omitted]])", json!({}), "{defaulted: argument default, nested: [[null]]}"),
        (r#"result: seen(strict: ["x", $omitted])"#, json!({}), "{defaulted: argument default, strict: [x, null]}"),
        (
            "result: seenRequiredDefaultFilter(filter: {required: $omitted})",
            json!({}),
            "{filter: {required: required field default}}",
        ),
        (
            "result: seen(plain: $omitted, filter: {defaulted: $omitted, include: $supplied})",
            json!({"supplied": ["A"]}),
            "{defaulted: argument default, filter: {defaulted: field default, include: [A]}}",
        ),
        (
            "... on Query { result: seen(plain: $omitted, list: $supplied) }",
            json!({"supplied": ["kept"]}),
            "{defaulted: argument default, list: [kept]}",
        ),
        (
            r#"result: seen(plain: "ok") bad: seenRequired(required: $omitted) @skip(if: true)"#,
            json!({}),
            "{defaulted: argument default, plain: ok}",
        ),
    ] {
        assert_eq!((json!(received), vec![]), probe("Query", selections, variables).await, "{selections}");
    }
    let found = probe("Mutation", "result: record(plain: $omitted, list: $supplied)", json!({"supplied": ["kept"]}));
    assert_eq!((json!("{defaulted: argument default, list: [kept]}"), vec![]), found.await);
}

#[tokio::test]
async fn a_subquery_fails_without_a_variable_that_it_needs() {
    for selections in [
        "result: seenRequired(required: $omitted)",
        "result: seenRequiredFilter(filter: {required: $omitted})",
        "result: marker @include(if: $omitted)",
        "result: marker @skip(if: $omitted)",
        r#"result: seen(plain: "ok") bad: seenRequired(required: $omitted)"#,
    ] {
        let (value, errors) = probe("Query", selections, json!({})).await;
        assert_eq!((Value::Null, 1), (value, errors.len()), "{selections}: {errors:?}");
    }
}

/// `down` runs itself one level lower, through a query, a mutation or a reference to a root field.
fn countdown() -> Runner {
    let sdl = "extend type Query { down(left: Int!): Int refer(left: Int!): Thing } type Thing { x: Int }
        extend type Mutation { down(left: Int!): Int }";
    let down = |is_mutation: bool| {
        Resolver::new(move |call| async move {
            let left = call.args.int("left")?;
            if left == 0 {
                return Ok(json!(0));
            }
            let text = format!("down(left: {})", left - 1);
            let data = match is_mutation {
                true => call.run_mutation(&text, json!({})).await?,
                false => call.run_query(&text, json!({})).await?,
            };
            Ok(json!(data.int("down")? + 1))
        })
    };
    let refer = Resolver::new(|call| async move {
        Ok(match call.args.int("left")? {
            0 => call.new_object("Thing", json!({ "x": 1 })),
            left => call.root_field("Thing", "refer", json!({ "left": left - 1 })),
        })
    });
    let module = module(sdl).field("Query.down", down(false)).field("Mutation.down", down(true));
    module.field("Query.refer", refer).engine()
}

/// Runs on a thread of a test, which has a stack of 2 MB like those of tokio.
#[tokio::test]
async fn resolvers_can_nest_operations_up_to_a_limit() {
    let runner = countdown();
    for operation in ["query", "mutation"] {
        let query = |left: i32| format!("{operation} {{ down(left: {left}) }}");
        runner.assert_data(&query(100), json!({ "down": 100 })).await;
        let errors = errors(&runner.run(&query(1_000_000)).await);
        assert!(errors[0].contains("100 operations within each other"), "{errors:?}");
    }
    runner.assert_data("{ refer(left: 99) { x } }", json!({ "refer": { "x": 1 } })).await;
    let errors = errors(&runner.run("{ refer(left: 1000000) { x } }").await);
    assert!(errors[0].contains("100 operations within each other"), "{errors:?}");
}

/// Each level starts two operations, so there would be 2^100 before the limit for the depth.
#[tokio::test]
async fn a_resolver_that_leads_to_itself_twice_ends() {
    let twice = Resolver::new(|call| async move {
        call.run_query("a: twice", json!({}))
            .await?
            .int("a")
            .and(call.run_query("b: twice", json!({})).await?.int("b"))?;
        Ok(json!(1))
    });
    let errors =
        errors(&module("extend type Query { twice: Int }").field("Query.twice", twice).engine().run("{ twice }").await);
    assert!(errors[0].contains("operations within each other"), "{errors:?}");
}

/// Each place that selected a field used to read it again, with everything below all of them: six levels took minutes.
#[tokio::test]
async fn a_field_that_is_selected_several_times_is_read_once() {
    let levels = 8;
    let level = |index: usize| {
        let next = index + 1;
        format!("fragment F{index} on Tree {{ next {{ ...F{next} }} next {{ ...F{next} }} }} ")
    };
    let fragments: String = (0..levels).map(level).collect();
    let text = format!("{fragments} fragment F{levels} on Tree {{ v }} fragment Main on Query {{ tree {{ ...F0 }} }}");
    let deepest = Resolver::new(move |call| {
        let text = text.clone();
        async move {
            let mut tree = child(&call.run_query(&text, json!({})).await?, "tree")?;
            for _ in 0..levels {
                tree = child(&tree, "next")?;
            }
            tree.json("v")
        }
    });
    let next = Resolver::new(|call| async move { Ok(call.new_object("Tree", json!({ "v": 1 }))) });
    let runner = module("extend type Query { deepest: Int tree: Tree } type Tree { next: Tree v: Int }")
        .field("Query.deepest", deepest)
        .object("Query.tree", json!({}))
        .field("Tree.next", next)
        .engine();
    let run = runner.assert_data("{ deepest }", json!({ "deepest": 1 }));
    tokio::time::timeout(Duration::from_secs(60), run).await.expect("it is fast");
}
