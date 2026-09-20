//! Turns the selections and variables declared for a resolver into required selection sets.
use std::sync::Arc;

use apollo_compiler::collections::{IndexMap, IndexSet};
use vd_shared_bootstrap::execution_registry::{ProviderVariablesAPIData, SelectionsBlockConfig};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};
use vd_shared_graphql::parsed_selections::ParsedSelections;

use crate::execution_attribution::ExecutionAttribution;
use crate::required_selection_set::{RequiredSelectionSet, RequiredSelectionSets};
use crate::selection_set_variable::SelectionSetVariable;
use crate::variables_resolver::{check_disjoint, from_selection_set_variables, validated, VariablesResolver};

#[derive(Default)]
pub struct AssemblyInput {
    pub object_selections: Option<ParsedSelections>,
    pub query_selections: Option<ParsedSelections>,
    pub variables: Vec<SelectionSetVariable>,
    pub provider_resolvers: Vec<Arc<dyn VariablesResolver>>,
    pub attribution: Option<ExecutionAttribution>,
}

/// Fails if a variable is unused, is provided twice or has no value. Without any selections the
/// result is empty, and the variables are not checked.
pub fn build_required_selection_sets(input: AssemblyInput) -> Result<RequiredSelectionSets, Throwable> {
    let AssemblyInput { object_selections, query_selections, variables, provider_resolvers, attribution } = input;
    let selections = || object_selections.iter().chain(&query_selections);
    if selections().next().is_none() {
        return Ok(RequiredSelectionSets::default());
    }
    let used: IndexSet<String> =
        selections().flat_map(|s| s.collect_variable_references()).map(|name| name.to_string()).collect();
    let mut declared: IndexSet<String> = variables.iter().map(|variable| variable.name().to_owned()).collect();
    declared.extend(provider_resolvers.iter().flat_map(|resolver| resolver.variable_names()));
    let unused: Vec<_> = declared.difference(&used).map(String::as_str).collect();
    if !unused.is_empty() {
        return Err(IllegalArgumentException(format!(
            "Cannot build required selection sets: found declarations for unused variables: {}",
            unused.join(", ")
        ))
        .into());
    }
    let mut resolvers = provider_resolvers;
    resolvers.extend(from_selection_set_variables(
        object_selections.as_ref(),
        query_selections.as_ref(),
        &variables,
        false,
        attribution.as_ref(),
    )?);
    check_disjoint(&resolvers)?;
    let resolvers: Vec<_> = resolvers.into_iter().map(validated).collect();
    let build = |selections: ParsedSelections| -> Result<_, Throwable> {
        let required = RequiredSelectionSet::new(selections, resolvers.clone(), false)?;
        Ok(Arc::new(required.with_attribution(attribution.clone())))
    };
    Ok(RequiredSelectionSets {
        object_selections: object_selections.map(build).transpose()?,
        query_selections: query_selections.map(build).transpose()?,
    })
}

/// Decodes the source of one variable from a registry config.
pub fn to_selection_set_variable(
    data: &ProviderVariablesAPIData,
    name: &str,
) -> Result<SelectionSetVariable, IllegalStateException> {
    match data.type_.as_str() {
        "fromArgument" => Ok(SelectionSetVariable::from_argument(name, &data.path)),
        "fromObjectField" => Ok(SelectionSetVariable::from_object_field(name, &data.path)),
        "fromQueryField" => Ok(SelectionSetVariable::from_query_field(name, &data.path)),
        other => Err(IllegalStateException(format!("Unknown variable provider type '{other}' for variable '{name}'"))),
    }
}

/// The variables that the selections of a resolver declare, first those of the object selections.
pub fn build_selection_set_variables(
    object_selections: Option<&SelectionsBlockConfig>,
    query_selections: Option<&SelectionsBlockConfig>,
) -> Result<Vec<SelectionSetVariable>, IllegalStateException> {
    let blocks = object_selections.into_iter().chain(query_selections);
    blocks
        .flat_map(|block| &block.variables_providers)
        .flat_map(|provider| {
            let names = provider.provided_variables.keys();
            names.map(|name| to_selection_set_variable(&provider.provider_variables_api_data, name))
        })
        .collect()
}

/// Parses entries such as `"name: Type"` into types by name. Blank entries are ignored.
pub fn parse_variable_type_entries<S: AsRef<str>>(
    entries: &[S],
) -> Result<IndexMap<String, String>, IllegalArgumentException> {
    let entries = entries.iter().map(|entry| entry.as_ref().trim()).filter(|entry| !entry.is_empty());
    entries
        .map(|entry| {
            let invalid = |problem| IllegalArgumentException(format!("Invalid @Variables entry '{entry}' — {problem}"));
            let parts: Vec<_> = entry.split(':').map(str::trim).collect();
            match parts[..] {
                ["", _] => Err(invalid("variable name is empty")),
                [_, ""] => Err(invalid("variable type is empty")),
                [name, variable_type] => Ok((name.to_owned(), variable_type.to_owned())),
                _ => Err(invalid("expected format 'name: Type'")),
            }
        })
        .collect()
}
