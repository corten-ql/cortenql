// Ported from MatParametersTest.kt.
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::IllegalStateException;
use serde_json::{json, Value as JsonValue};

use super::execution_test_helpers::{value, Setup};
use super::key_tree_test::parse_tree;
use super::{failure, key, key_with, map, name, object_type};
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::DefaultMaterializedFieldValueReader;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::runtime::execution::object_engine_result::{Key, ObjectEngineResult};
use crate::runtime::execution::parameters::{
    ChildQueryPlanTarget, ExecutionOrigin, ExecutionParameters, PlanParameters,
};
use crate::runtime::mat::{
    selected_key_tree, FilterResult, KeyTree, LedgerMatSource, MatLedgerImpl, MatParameters, MatPath, MatSource,
    NullMat, OutputFilter, Segment,
};
use crate::runtime::value::Outcome;
use crate::runtime::value::Value;

/// The parameters that the field is fetched with. The fields on the way to it must have a value.
pub async fn capture(setup: Setup, coordinate: &str, query: &str) -> Arc<ExecutionParameters> {
    let captured = Arc::<Mutex<Option<Arc<ExecutionParameters>>>>::default();
    let found = captured.clone();
    let setup = setup.fetch(coordinate, move |environment| {
        found.lock().unwrap().get_or_insert_with(|| environment.parameters.clone());
        value(JsonValue::Null)
    });
    setup.run(query).await;
    let parameters = captured.lock().unwrap().take();
    parameters.expect("the field was fetched")
}

pub fn object<const N: usize>(
    parameters: &ExecutionParameters,
    type_name: &str,
    fields: [(&str, EngineValue); N],
) -> Arc<dyn EngineObjectData> {
    let object_type = object_type(&parameters.request.active_schema, type_name);
    let fields = fields.into_iter().map(|(name, value)| (name.to_owned(), value));
    Arc::new(ResolvedEngineObjectData::new(object_type, fields.collect()))
}
fn ledger() -> MatLedgerImpl {
    MatLedgerImpl::new("Foo".into(), Box::new(NullMat), Arc::new(DefaultMaterializedFieldValueReader))
}
fn source() -> LedgerMatSource {
    LedgerMatSource::new(Arc::new(ledger()))
}
fn on_type(parameters: &ExecutionParameters, type_name: &str, source: MatSource) -> ObjectEngineResult {
    ObjectEngineResult::new(object_type(&parameters.request.active_schema, type_name), Some(Arc::new(source)))
}
fn segment(type_name: &str, key: Key) -> Segment {
    Segment { object_type: name(type_name), key, indices: vec![] }
}
/// For an object that was reached through these fields.
fn try_below(parameters: &Arc<ExecutionParameters>, segments: &[Segment], shape: &str) -> Outcome<MatParameters> {
    let mut current = MatSource::Ledger(source());
    let mut parent_type = name("Query");
    for segment in segments {
        current = MatSource::Embedded {
            parent_type: object_type(&parameters.request.active_schema, &parent_type),
            parent: Arc::new(current),
            segment: segment.clone(),
        };
        parent_type = segment.object_type.clone();
    }
    let object = on_type(parameters, &parent_type, current);
    MatParameters::create(&object, &parse_tree(shape), parameters)
}
fn below(parameters: &Arc<ExecutionParameters>, segments: &[Segment], shape: &str) -> MatParameters {
    try_below(parameters, segments, shape).unwrap()
}
fn text(parameters: &ExecutionParameters) -> String {
    let selections = parameters.selection_set.to_ast(parameters.request.active_schema.schema());
    let printed: Vec<_> = selections.iter().map(|s| s.serialize().no_indent().to_string()).collect();
    printed.join(" ")
}

#[tokio::test]
async fn for_the_root_of_a_ledger() {
    let parameters = capture(Setup::new("type Query { x: Int y: Int }"), "Query.x", "{ x }").await;
    let only_x = |_: &_, key: &Key, _| match *key.name() == "x" {
        true => FilterResult::KeepAndRecurse,
        false => FilterResult::Drop,
    };
    let source = LedgerMatSource { mat_filter: Arc::new(only_x), root_node_id: Some("Query:1".into()), ..source() };
    let object = on_type(&parameters, "Query", MatSource::Ledger(source.clone()));
    let shape = parse_tree("Query.x Query.y");
    let result = MatParameters::create(&object, &shape, &parameters).unwrap();
    assert!(Arc::ptr_eq(&source.ledger, &result.ledger));
    assert_eq!(parse_tree("Query.x"), result.requested_shape);
    assert!(Arc::ptr_eq(&parameters, &result.parameters));
    assert_eq!(MatPath::root(name("Query")), result.path);
    assert_eq!(Some("Query:1"), result.root_node_id.as_deref());
}

#[tokio::test]
async fn without_a_source() {
    let parameters = capture(Setup::new("type Query { x: Int }"), "Query.x", "{ x }").await;
    let object = ObjectEngineResult::new(object_type(&parameters.request.active_schema, "Query"), None);
    let result = MatParameters::create(&object, &KeyTree::empty(), &parameters);
    let error = failure::<IllegalStateException>(result);
    assert_eq!("MatParameters requires a ledger-backed OER, found no backing at Query", (*error).to_string());
}

#[tokio::test]
async fn for_objects_below_the_root() {
    let setup = Setup::new("type Query { a: A } type A { b: B } type B { x: Int }");
    let setup = setup.fetch_value("Query.a", json!({ "b": {} }));
    let parameters = capture(setup, "B.x", "{ a { b { x } } }").await;
    let segments = [segment("A", key("a")), segment("B", key("b"))];
    let result = below(&parameters, &segments, "B.x");
    assert_eq!(MatPath { root_type: name("Query"), segments: segments.to_vec() }, result.path);
    let expected = parse_tree("Query.a[A.b[B.x]]");
    assert_eq!(expected, result.requested_shape);
    assert_eq!("a { b { x } }", text(&result.parameters));
    assert_eq!(expected, selected_key_tree(&result.parameters).unwrap());
    assert!(matches!(result.parameters.origin, ExecutionOrigin::Root));

    let unknown = [segment("A", key("a")), segment("B", key("other"))];
    failure::<IllegalStateException>(try_below(&parameters, &unknown, "B.x"));
}

/// What a field requires is read from the object around it. That object came from another field, even if it has
/// the same name.
#[tokio::test]
async fn a_field_does_not_lead_to_the_object_around_it() {
    let setup = Setup::new("type Query { a: A } type A { a: A x: Int }").fetch_value("Query.a", json!({}));
    let field = capture(setup, "A.a", "{ a { a { x } } }").await;
    let ExecutionOrigin::Field(object) = &field.origin else { panic!("not a field") };
    let requirement = ExecutionParameters {
        origin: ExecutionOrigin::ChildQueryPlan(field.clone(), ChildQueryPlanTarget::CurrentObjectResult),
        ..ExecutionParameters::clone(object)
    };
    let result = below(&Arc::new(requirement), &[segment("A", key("a"))], "A.x");
    assert!(matches!(result.parameters.origin, ExecutionOrigin::Root));
}

/// Only the ID of the node itself is known without its resolver.
#[tokio::test]
async fn objects_below_a_node_have_their_own_id() {
    let setup = Setup::new("type Query { a: A } type A { id: ID }").fetch_value("Query.a", json!({}));
    let parameters = capture(setup, "A.id", "{ a { id } }").await;
    let filter = || -> Arc<OutputFilter> { Arc::new(OutputFilter::for_node(Arc::new(|_, _| false))) };
    let node = LedgerMatSource { mat_filter: filter(), ..source() };
    let embedded = MatSource::Embedded {
        parent_type: object_type(&parameters.request.active_schema, "Query"),
        parent: Arc::new(MatSource::Ledger(node.clone())),
        segment: segment("A", key("a")),
    };
    for (source, expected) in [(embedded, "Query.a[A.id]"), (MatSource::Ledger(node), "")] {
        let object = on_type(&parameters, "A", source);
        let result = MatParameters::create(&object, &parse_tree("A.id"), &parameters).unwrap();
        assert_eq!(parse_tree(expected), result.requested_shape);
    }
}

/// A resolver that is run again for these parameters must not wait for a batch with its first run.
#[tokio::test]
async fn going_back_to_the_root_keeps_the_depth() {
    let setup = Setup::new("type Query { a: A } type A { x: Int }").fetch_value("Query.a", json!({}));
    let parameters = capture(setup, "A.x", "{ a { x } }").await;
    let deeper = ExecutionParameters { mat_batch_depth: 2, ..ExecutionParameters::clone(&parameters) };
    let result = below(&Arc::new(deeper), &[segment("A", key("a"))], "A.x");
    assert_eq!(2, result.parameters.mat_batch_depth);
}

/// The fields on the way can have other variables with the same names.
#[tokio::test]
async fn variables_of_outer_fields_are_inlined() {
    let setup = Setup::new("type Query { f(arg: Int!): Foo } type Foo { x: Int }").fetch_value("Query.f", json!({}));
    let parameters = capture(setup, "Foo.x", "query ($v: Int! = 1) { f(arg: $v) { x } }").await;
    let ExecutionOrigin::Field(object) = &parameters.origin else { panic!("not a field") };
    let child = ExecutionParameters {
        plan: Arc::new(PlanParameters {
            coerced_variables: Arc::new(map(json!({ "v": 2 }))),
            ..PlanParameters::clone(&object.plan)
        }),
        is_child_plan: true,
        ..ExecutionParameters::clone(object)
    };
    let segments = [segment("Foo", key_with("f", None, json!({ "arg": 1 })))];
    let result = below(&Arc::new(child), &segments, "Foo.x");
    assert_eq!("f(arg: 1) { x }", text(&result.parameters));
}

#[tokio::test]
async fn union_members_keep_their_type_condition() {
    let sdl = "type Query { f: U } union U = A | B type A { g: G } type B { y: Int } type G { x: Int }";
    let setup = Setup::new(sdl).fetch("Query.f", |environment| {
        Ok(Value::Ready(EngineValue::Object(object(&environment.parameters, "A", [("g", json!({}).into())]))))
    });
    let parameters = capture(setup, "G.x", "{ f { ... on A { g { x } } } }").await;
    let result = below(&parameters, &[segment("A", key("f")), segment("G", key("g"))], "");
    assert_eq!("f { ... on A { g { x } } }", text(&result.parameters));
}
