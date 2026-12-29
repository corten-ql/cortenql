//! Checks the oracle itself, with examples from the specification. Their expected values come from its text.
use std::collections::BTreeMap;

use serde_json::{json, Value as JsonValue};

use super::*;
use crate::case::{Behaviour, DataSpec, OperationSpec, ResolverSpec, Timing, World, WorldObject};
use crate::gen::schemas::parse;

fn field(name: &str) -> FieldSelection {
    let (arguments, conditions, selections) = Default::default();
    FieldSelection { alias: None, name: name.into(), arguments, conditions, selections }
}
fn leaf(name: &str) -> Selection {
    Selection::Field(field(name))
}
fn with(name: &str, selections: Vec<Selection>) -> Selection {
    Selection::Field(FieldSelection { selections, ..field(name) })
}
fn argument(name: &str, argument: &str, value: InputValue) -> Selection {
    Selection::Field(FieldSelection { arguments: vec![(argument.into(), value)], ..field(name) })
}
fn scalar(value: JsonValue) -> WorldValue {
    WorldValue::Scalar(value)
}
fn object(id: &ObjectId, fields: &[(&str, WorldValue)]) -> WorldObject {
    let fields: BTreeMap<_, _> = fields.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect();
    WorldObject { id: id.clone(), fields }
}
fn query(sdl: &str, objects: Vec<WorldObject>, selections: Vec<Selection>) -> Case {
    let operation = OperationDefinition { kind: OperationKind::Query, name: None, variables: vec![], selections };
    let operation = OperationSpec { operations: vec![operation], fragments: vec![], operation_name: None };
    let (resolvers, data, variables) = Default::default();
    Case {
        schema: parse(sdl),
        world: World { objects },
        resolvers,
        nodes: vec![],
        checkers: vec![],
        data,
        is_by_reference: false,
        events: Vec::new(),
        operation,
        variables,
    }
}
fn data(case: &Case) -> String {
    crate::validity::check(case).unwrap();
    execute(case).data.unwrap().to_string()
}
fn errors(response: &Response) -> Vec<String> {
    response.errors.iter().map(|(path, kind)| format!("{path} {kind:?}")).collect()
}

#[test]
fn merges_fields_in_the_order_of_their_first_selection() {
    let root = ObjectId::root("Query");
    let objects = vec![object(&root, &[("q", WorldValue::Object(root.clone())), ("x", scalar(json!(1)))])];
    let below = |name| with("q", vec![leaf(name)]);
    let inline = |selections| Selection::Inline { on: None, conditions: vec![], selections };
    let selections = vec![below("x"), leaf("x"), inline(vec![below("__typename")]), leaf("__typename")];
    let case = query("type Query { x: Int, q: Query }", objects, selections);
    assert_eq!(r#"{"q":{"x":1,"__typename":"Query"},"x":1,"__typename":"Query"}"#, data(&case));
    assert_eq!(1, execute(&case).calls.iter().filter(|call| call.coordinate == "Query.q").count());
}

#[test]
fn skips_and_includes() {
    let condition = |kind, value| Condition { kind, value: InputValue::Boolean(value) };
    // The table of section 3.13.2.
    for (skip, include, is_kept) in
        [(false, true, true), (false, false, false), (true, true, false), (true, false, false)]
    {
        let conditions = vec![condition(ConditionKind::Skip, skip), condition(ConditionKind::Include, include)];
        let x = Selection::Field(FieldSelection { conditions, ..field("x") });
        let objects = vec![object(&ObjectId::root("Query"), &[("x", scalar(json!(1)))])];
        let case = query("type Query { x: Int }", objects, vec![x]);
        assert_eq!(if is_kept { r#"{"x":1}"# } else { "{}" }, data(&case));
    }
}

#[test]
fn propagates_null_to_the_nearest_nullable_place() {
    // The combinations of section 6.4.4: where a null in a list ends up.
    for (ty, expected, nulled) in [
        ("[Int]", r#"{"x":[1,null]}"#, vec![]),
        ("[Int]!", r#"{"x":[1,null]}"#, vec![]),
        ("[Int!]", r#"{"x":null}"#, vec!["/x"]),
        ("[Int!]!", "null", vec![""]),
    ] {
        let x = WorldValue::List(vec![scalar(json!(1)), scalar(json!(2))]);
        let objects = vec![object(&ObjectId::root("Query"), &[("x", x)])];
        let mut case = query(&format!("type Query {{ x: {ty} }}"), objects, vec![leaf("x")]);
        let result = Behaviour::NullItem(vec![1]);
        case.resolvers.push(ResolverSpec {
            coordinate: "Query.x".into(),
            result,
            timing: Timing::Ready,
            requires: Default::default(),
            is_batching: false,
            is_selective: false,
        });
        let response = execute(&case);
        assert_eq!(expected, response.data.as_ref().unwrap().to_string(), "{ty}");
        assert_eq!(nulled, response.nulled.iter().map(ToString::to_string).collect::<Vec<_>>());
        let expected = if ty.contains("Int!") { vec!["/x[1] NonNull"] } else { vec![] };
        assert_eq!(expected, errors(&response));
    }
}

#[test]
fn a_failure_is_one_error_also_where_null_is_not_allowed() {
    let (root, child) = (ObjectId::root("Query"), ObjectId::new("Child", "1"));
    let child_fields = [("a", scalar(json!(1))), ("b", scalar(json!(2)))];
    let objects = vec![object(&root, &[("child", WorldValue::Object(child.clone()))]), object(&child, &child_fields)];
    let sdl = "type Query { child: Child } type Child { a: Int!, b: Int! }";
    let mut case = query(sdl, objects, vec![with("child", vec![leaf("a"), leaf("b")])]);
    for (field, result) in [("a", Behaviour::Fail("no".into())), ("b", Behaviour::Null)] {
        case.data.push(DataSpec { object: child.clone(), field: field.into(), result, timing: Timing::Ready });
    }
    assert_eq!(r#"{"child":null}"#, data(&case));
    // Both fields are executed, and an implementation may drop one of the errors.
    assert_eq!(vec!["/child/a Resolver", "/child/b NonNull"], errors(&execute(&case)));
}

/// The table of section 6.4.1, with the arguments as the resolver gets them.
#[test]
fn coerces_arguments() {
    let sdl = "type Query { x(a: Int, d: Int = 5, n: Int! = 6): Int }";
    let arguments = |name: &str, value: InputValue, variable: Option<(&str, Option<JsonValue>)>| {
        let objects = vec![object(&ObjectId::root("Query"), &[("x", scalar(json!(1)))])];
        let mut case = query(sdl, objects, vec![argument("x", name, value)]);
        if let Some((definition, value)) = variable {
            let (ty, default) = definition.split_once('=').map_or((definition, None), |(ty, d)| (ty, d.parse().ok()));
            let default = default.map(InputValue::Int);
            let definition = crate::case::InputSpec { name: "v".into(), ty: ty.parse().unwrap(), default };
            case.operation.operations[0].variables.push(definition);
            case.variables.extend(value.map(|value| ("v".to_owned(), value)));
        }
        crate::validity::check(&case).unwrap();
        let response = execute(&case);
        match &response.calls[..] {
            [call] => JsonValue::Object(call.arguments.clone()).to_string(),
            _ => errors(&response).join(","),
        }
    };
    let variable = || InputValue::Variable("v".into());
    assert_eq!(r#"{"a":null,"d":5,"n":6}"#, arguments("a", InputValue::Null, None));
    assert_eq!(r#"{"d":null,"n":6}"#, arguments("d", InputValue::Null, None));
    assert_eq!(r#"{"d":5,"n":6}"#, arguments("a", variable(), Some(("Int", None))));
    assert_eq!(r#"{"a":null,"d":5,"n":6}"#, arguments("a", variable(), Some(("Int", Some(json!(null))))));
    assert_eq!(r#"{"d":5,"n":6}"#, arguments("d", variable(), Some(("Int", None))));
    assert_eq!(r#"{"d":8,"n":6}"#, arguments("d", variable(), Some(("Int=8", None))));
    assert_eq!(r#"{"d":5,"n":6}"#, arguments("n", variable(), Some(("Int", None))));
    // Validation allows the variable because of the default, and then the null is an error of the field.
    assert_eq!("/x Coercion", arguments("n", variable(), Some(("Int", Some(json!(null))))));
    // A missing or wrong variable rejects the request.
    assert_eq!(" Request", arguments("a", variable(), Some(("Int!", None))));
    assert_eq!(" Request", arguments("a", variable(), Some(("Int", Some(json!("one"))))));
    assert_eq!(" Request", arguments("a", variable(), Some(("Int", Some(json!("1"))))));
}

#[test]
fn coerces_input_objects_and_lists() {
    let sdl = "input I { a: Int, b: [[Int]], c: Int = 0, i: I } input O @oneOf { x: Int, y: Int }
               enum E { P }
               type Query { x(i: I, o: O, f: Float, d: ID, e: E): Int }";
    let schema = parse(sdl);
    let coerce = |ty: &str, value: JsonValue| {
        let definition = crate::case::InputSpec { name: "v".into(), ty: ty.parse().unwrap(), default: None };
        let given = JsonMap::from_iter([("v".to_owned(), value)]);
        coerce_variable_values(&schema, &[definition], &given).map(|coerced| coerced["v"].to_string())
    };
    let ok = |text: &str| Ok(text.to_owned());
    assert_eq!(ok(r#"{"a":null,"b":[[1]],"c":0}"#), coerce("I", json!({"a": null, "b": 1})));
    assert_eq!(ok(r#"{"b":[[1],null],"c":2}"#), coerce("I", json!({"b": [1, null], "c": 2})));
    assert_eq!(ok("[]"), coerce("[Int!]!", json!([])));
    assert_eq!(ok(r#""7""#), coerce("ID", json!(7)));
    assert_eq!(ok(r#""P""#), coerce("E", json!("P")));
    assert_eq!(ok(r#"{"x":1}"#), coerce("O", json!({"x": 1})));
    for (ty, value) in [
        ("I", json!({"z": 1})),
        ("Int", json!(2_147_483_648_i64)),
        ("Int", json!(1.5)),
        ("[Int!]", json!([null])),
        ("E", json!("Q")),
        ("O", json!({"x": 1, "y": 1})),
        ("O", json!({"x": null})),
        ("O", json!({})),
    ] {
        assert!(coerce(ty, value.clone()).is_err(), "{value} as {ty}");
    }
}

#[test]
fn fields_of_an_object_in_a_list_can_share_a_call() {
    use crate::normalize::{compare, Event, Observed};
    let (root, child) = (ObjectId::root("Query"), ObjectId::new("Child", "1"));
    let of = |child: &ObjectId| WorldValue::Object(child.clone());
    let root_fields = [("one", of(&child)), ("list", WorldValue::List(vec![of(&child)]))];
    let objects = vec![object(&root, &root_fields), object(&child, &[("x", scalar(json!(1)))])];
    let sdl = "type Query { one: Child, list: [Child] } type Child { x: Int }";
    let is_accepted = |parent: &str, is_batching: bool, is_selective: bool, calls: usize| {
        let alias = Selection::Field(FieldSelection { alias: Some("y".into()), ..field("x") });
        let mut case = query(sdl, objects.clone(), vec![with(parent, vec![leaf("x"), alias])]);
        let (result, timing, requires) = (Behaviour::World, Timing::Ready, Default::default());
        let coordinate = "Child.x".into();
        case.resolvers.push(ResolverSpec { coordinate, result, timing, requires, is_batching, is_selective });
        let expected = execute(&case);
        // The fields of the query type always have a resolver.
        let coordinates = std::iter::once(format!("Query.{parent}")).chain(vec!["Child.x".into(); calls]);
        let start = |(call, coordinate)| Event::Start { call, coordinate, arguments: JsonMap::new() };
        let journal = coordinates.enumerate().map(start).collect();
        compare(&expected, &Observed { data: expected.data.clone(), journal, ..Observed::default() }).is_ok()
    };
    assert!(is_accepted("list", true, false, 2));
    assert!(is_accepted("list", true, false, 1));
    assert!(!is_accepted("list", true, false, 0));
    assert!(!is_accepted("list", true, false, 3));
    // Without a list, a batch or a fixed set of fields, each one has its own.
    assert!(!is_accepted("one", true, false, 1));
    assert!(!is_accepted("list", false, false, 1));
    assert!(!is_accepted("list", true, true, 1));
}

#[test]
fn finds_the_list_and_not_a_list_in_the_arguments() {
    assert_eq!(Some("/q:q{}"), outermost_list("/q:q{}[0][12]/x:x{}[3]"));
    assert_eq!(Some(r#"/q:q{"a":[1]}"#), outermost_list(r#"/q:q{"a":[1]}[0]"#));
    assert_eq!(None, outermost_list(r#"/q:q{"a":[[1],2]}/x:x{}"#));
}
