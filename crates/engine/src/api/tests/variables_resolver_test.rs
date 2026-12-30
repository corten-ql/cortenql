use std::any::Any;
use std::sync::Arc;

use cortenql_errors::error::{Error, InvalidArgumentError, MessageError};
use cortenql_graphql::parsed_selections::ParsedSelections;
use serde_json::{json, Value};

use super::stubs::context;
use super::{failure, map, object_data, query_type};
use crate::api::errors::GraphQLBuildError;
use crate::api::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{
    check_disjoint, constant, from_selection_set_variables, resolve_all, variable_names, Empty, ResolveContext,
    VariablesResolver,
};
use crate::api::JsonMap;

type Resolvers = Result<Vec<Arc<dyn VariablesResolver>>, Error>;

fn build(object: &str, query: Option<&str>, variables: &[SelectionSetVariable]) -> Resolvers {
    let parse = |text: &str| match text {
        "" => ParsedSelections::empty("Query"),
        text => parse_selections("Query", text).unwrap(),
    };
    from_selection_set_variables(Some(&parse(object)), query.map(parse).as_ref(), variables, false, None)
}
/// Resolves with `{ a: 1, b: 2 }` as the object.
async fn resolve(resolvers: &[Arc<dyn VariablesResolver>], arguments: Value) -> Result<JsonMap, Error> {
    let object_data = object_data(&query_type("a: Int b: Int"), json!({ "a": 1, "b": 2 }));
    let resolve_context = ResolveContext { object_data, arguments: Arc::new(map(arguments)) };
    resolve_all(resolvers, &resolve_context, &context()).await
}
fn is_empty_resolver(resolver: &Arc<dyn VariablesResolver>) -> bool {
    (&**resolver as &dyn Any).is::<Empty>()
}

#[test]
fn constants() {
    assert!(is_empty_resolver(&constant(JsonMap::new())));
    assert!(!is_empty_resolver(&constant(map(json!({ "a": 1 })))));
}
#[tokio::test]
async fn from_arguments() {
    assert!(build("", Some(""), &[]).unwrap().is_empty());
    let variables = [SelectionSetVariable::from_argument("a", "x.y"), SelectionSetVariable::from_argument("b", "z")];
    let resolvers = build("", Some(""), &variables).unwrap();
    let arguments = json!({ "x": { "y": 1 }, "z": 2 });
    assert_eq!(Ok(map(json!({ "a": 1, "b": 2 }))), resolve(&resolvers, arguments).await);
}
#[tokio::test]
async fn from_fields() {
    let variables =
        [SelectionSetVariable::from_object_field("o", "a"), SelectionSetVariable::from_query_field("q", "b")];
    let resolvers = build("a", Some("b"), &variables).unwrap();
    assert_eq!(Ok(map(json!({ "o": 1, "q": 2 }))), resolve(&resolvers, json!({})).await);
}
#[test]
fn invalid_paths() {
    for path in ["", "a"] {
        let object = [SelectionSetVariable::from_object_field("a", path)];
        failure::<InvalidArgumentError>(build("", Some(""), &object));
        let query = [SelectionSetVariable::from_query_field("a", path)];
        failure::<InvalidArgumentError>(build("", Some(""), &query));
    }
    failure::<MessageError>(build("", None, &[SelectionSetVariable::from_query_field("a", "a")]));
}
#[test]
fn duplicate_and_unknown_variables() {
    let variable = SelectionSetVariable::from_argument("a", "x");
    failure::<MessageError>(build("", None, &[variable.clone(), variable]));
    let error = failure::<MessageError>(build("a(x: $b)", None, &[SelectionSetVariable::from_object_field("a", "a")]));
    assert!(error.to_string().ends_with("Unknown variable b"));
}
#[test]
fn variables_of_variables() {
    let variables = [
        SelectionSetVariable::from_object_field("a", "a"),
        SelectionSetVariable::from_object_field("b", "b"),
        SelectionSetVariable::from_argument("c", "x"),
    ];
    let resolvers = build("a(x: $b) b(x: $c)", None, &variables).unwrap();
    assert_eq!(3, resolvers.len());
    let required = |resolver: &Arc<dyn VariablesResolver>| resolver.required_selection_set().unwrap().clone();
    let a = resolvers.iter().find(|resolver| resolver.variable_names().contains("a")).unwrap();
    let b = required(a).variables_resolvers()[0].clone();
    assert!(b.variable_names().contains("b"));
    assert!(variable_names(required(&b).variables_resolvers()).contains("c"));
}
#[test]
fn cycles() {
    let a = SelectionSetVariable::from_object_field("a", "a");
    let error = failure::<GraphQLBuildError>(build("a(x: $a)", None, std::slice::from_ref(&a)));
    assert_eq!("Detected cycle for variable `a` in selection set:\n{\n  a(x: $a)\n}", error.to_string());
    let b = SelectionSetVariable::from_object_field("b", "b");
    let error = failure::<GraphQLBuildError>(build("a(x: $b) b(x: $a)", None, &[a, b]));
    assert!(error.to_string().starts_with("Detected cycle for variable"), "{error}");
}
#[test]
fn a_wrong_path_is_reported_before_a_circle() {
    let variables =
        [SelectionSetVariable::from_object_field("a", "a"), SelectionSetVariable::from_object_field("b", "missing")];
    let error = failure::<InvalidArgumentError>(build("a(x: $a)", None, &variables));
    assert!(error.to_string().starts_with("No selections found for path `[missing]`"), "{error}");
}
#[test]
fn variables_come_after_those_that_they_use() {
    let variables = [
        SelectionSetVariable::from_object_field("a", "a"),
        SelectionSetVariable::from_argument("c", "x"),
        SelectionSetVariable::from_object_field("b", "b"),
    ];
    let resolvers = build("a(x: $b) b(x: $c)", None, &variables).unwrap();
    assert!(variable_names(&resolvers).iter().eq(["c", "b", "a"]));
}
#[test]
fn for_checker_is_passed_on() {
    let selections = parse_selections("Query", "a").unwrap();
    let variables = [SelectionSetVariable::from_object_field("a", "a")];
    for for_checker in [true, false] {
        let resolvers = from_selection_set_variables(Some(&selections), None, &variables, for_checker, None).unwrap();
        assert_eq!(for_checker, resolvers[0].required_selection_set().unwrap().for_checker());
    }
}
#[tokio::test]
async fn objects_are_not_variable_values() {
    let query = query_type("a: Query");
    let mut outer = ResolvedEngineObjectData::builder(query.clone());
    outer.put("a", object_data(&query, json!({})));
    let resolvers = build("a { __typename }", None, &[SelectionSetVariable::from_object_field("v", "a")]).unwrap();
    let resolve_context = ResolveContext { object_data: outer.build(), arguments: Arc::default() };
    failure::<MessageError>(resolve_all(&resolvers, &resolve_context, &context()).await);
}

#[tokio::test]
async fn lists_of_resolvers() {
    let [a, b] = [json!({ "a": 1 }), json!({ "b": 2 })].map(|values| constant(map(values)));
    assert!(variable_names(&[]).is_empty());
    assert!(variable_names(&[a.clone(), b.clone()]).iter().eq(["a", "b"]));
    assert_eq!(Ok(JsonMap::new()), resolve(&[], json!({})).await);
    assert_eq!(Ok(map(json!({ "a": 1, "b": 2 }))), resolve(&[a.clone(), b.clone()], json!({})).await);
    check_disjoint(&[]).unwrap();
    check_disjoint(&[a.clone(), b]).unwrap();
    failure::<MessageError>(check_disjoint(&[a.clone(), a]));
}
