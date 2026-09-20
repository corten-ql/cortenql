use std::collections::BTreeMap;

use apollo_compiler::collections::IndexMap;
use vd_shared_bootstrap::execution_registry::{
    ProviderVariablesAPIData, SelectionsBlockConfig, VariableProviderEntryConfig,
};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException};

use super::failure;
use crate::execution_attribution::ExecutionAttribution;
use crate::required_selection_set::RequiredSelectionSets;
use crate::required_selection_set_support::{
    build_required_selection_sets, build_selection_set_variables, parse_variable_type_entries,
    to_selection_set_variable, AssemblyInput,
};
use crate::selection_set_variable::SelectionSetVariable;
use crate::selections_parser::parse_selections;
use crate::variables_resolver::{constant, variable_names};

fn data(type_: &str, path: &str) -> ProviderVariablesAPIData {
    ProviderVariablesAPIData { type_: type_.into(), path: path.into() }
}
fn block(providers: &[(&[&str], &str, &str)]) -> SelectionsBlockConfig {
    let provider = |(names, type_, path): &(&[&str], &str, &str)| VariableProviderEntryConfig {
        provided_variables: names.iter().map(|name| (name.to_string(), "! Int".to_owned())).collect::<BTreeMap<_, _>>(),
        provider_variables_api_data: data(type_, path),
    };
    SelectionsBlockConfig {
        selections: "fragment _ on Query { foo }".into(),
        variables_providers: providers.iter().map(provider).collect(),
    }
}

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
fn decodes_variables() {
    let decode = |type_| to_selection_set_variable(&data(type_, "p"), "v");
    assert_eq!(Ok(SelectionSetVariable::from_argument("v", "p")), decode("fromArgument"));
    assert_eq!(Ok(SelectionSetVariable::from_object_field("v", "p")), decode("fromObjectField"));
    assert_eq!(Ok(SelectionSetVariable::from_query_field("v", "p")), decode("fromQueryField"));
    assert_eq!("Unknown variable provider type 'other' for variable 'v'", decode("other").unwrap_err().to_string());
}
#[test]
fn collects_variables() {
    assert_eq!(Ok(Vec::new()), build_selection_set_variables(None, None));
    assert_eq!(Ok(Vec::new()), build_selection_set_variables(Some(&block(&[])), None));
    let object = block(&[(&["b", "c"], "fromObjectField", "obj")]);
    let query = block(&[(&["a"], "fromQueryField", "query")]);
    let expected = vec![
        SelectionSetVariable::from_object_field("b", "obj"),
        SelectionSetVariable::from_object_field("c", "obj"),
        SelectionSetVariable::from_query_field("a", "query"),
    ];
    assert_eq!(Ok(expected), build_selection_set_variables(Some(&object), Some(&query)));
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
