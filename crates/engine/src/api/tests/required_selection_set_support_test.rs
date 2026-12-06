use apollo_compiler::collections::IndexMap;
use viaduct_errors::throwable::{IllegalArgumentException, IllegalStateException};

use super::failure;
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::RequiredSelectionSets;
use crate::api::required_selection_set_support::{
    build_required_selection_sets, parse_variable_type_entries, AssemblyInput,
};
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{constant, variable_names};

#[test]
fn no_selections() {
    let input =
        AssemblyInput { variables: vec![SelectionSetVariable::from_argument("unused", "arg")], ..Default::default() };
    assert_eq!(RequiredSelectionSets::default(), build_required_selection_sets(input).unwrap());
}
#[test]
fn variables_can_be_used_in_fragments() {
    let text = "fragment Main on Query { ...Part } fragment Part on Query { ...Nested }
        fragment Nested on Query { foo(x: $used) } fragment Unused on Query { foo(x: $ignored) }";
    let attribution = ExecutionAttribution::from_resolver("ExampleResolver");
    let result = build_required_selection_sets(AssemblyInput {
        object_selections: Some(parse_selections("Query", text).unwrap()),
        variables: vec![SelectionSetVariable::from_argument("used", "arg")],
        attribution: Some(attribution.clone()),
        ..Default::default()
    });
    let object_selections = result.unwrap().object_selections.unwrap();
    assert!(variable_names(object_selections.variables_resolvers()).iter().eq(["used"]));
    assert_eq!(Some(&attribution), object_selections.attribution());
}
#[test]
fn variables_from_fields_have_an_attribution() {
    let result = build_required_selection_sets(AssemblyInput {
        object_selections: Some(parse_selections("Query", "foo(x: $fromField) baz").unwrap()),
        variables: vec![SelectionSetVariable::from_object_field("fromField", "baz")],
        attribution: Some(ExecutionAttribution::from_resolver("ExampleResolver")),
        ..Default::default()
    });
    let object_selections = result.unwrap().object_selections.unwrap();
    let [resolver] = object_selections.variables_resolvers() else { panic!() };
    assert_eq!(
        Some(&ExecutionAttribution::from_variables_resolver("RESOLVER:ExampleResolver")),
        resolver.required_selection_set().unwrap().attribution()
    );
}
#[test]
fn invalid_variables() {
    let build = |variables: Vec<SelectionSetVariable>| {
        let provided = serde_json::Map::from_iter([("a".to_owned(), 1.into())]);
        build_required_selection_sets(AssemblyInput {
            query_selections: Some(parse_selections("Query", "foo(x: $a)").unwrap()),
            variables,
            provider_resolvers: vec![constant(provided)],
            ..Default::default()
        })
    };
    build(Vec::new()).unwrap();
    let error = failure::<IllegalArgumentException>(build(vec![SelectionSetVariable::from_argument("b", "x")]));
    assert!(error.to_string().ends_with("found declarations for unused variables: b"));
    failure::<IllegalStateException>(build(vec![SelectionSetVariable::from_argument("a", "x")]));
}

#[test]
fn parses_variable_types() {
    let expected =
        IndexMap::from_iter([("a".to_owned(), "Int!".to_owned()), ("b".to_owned(), "String".to_owned())]);
    assert_eq!(Ok(expected), parse_variable_type_entries(&["", "  a :  Int! ", "   ", "\t", "b: String"]));
    assert_eq!(Ok(IndexMap::default()), parse_variable_type_entries::<&str>(&[]));
    for (entry, problem) in [
        ("noColon", "expected format 'name: Type'"),
        ("a: b: c", "expected format 'name: Type'"),
        (": Int!", "variable name is empty"),
        ("a: ", "variable type is empty"),
    ] {
        let error = failure::<IllegalArgumentException>(parse_variable_type_entries(&[entry]));
        assert!(error.to_string().ends_with(problem), "{error}");
    }
}
