//! Turns the selections and variables declared for a resolver into required selection sets.
use std::sync::Arc;

use apollo_compiler::collections::{IndexMap, IndexSet};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_graphql::parsed_selections::ParsedSelections;

use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSets};
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::variables_resolver::{check_disjoint, from_selection_set_variables, validated, VariablesResolver};

/// What a resolver declares about its required selections.
#[derive(Default)]
pub struct AssemblyInput {
    /// The selections on the parent object of the field.
    pub object_selections: Option<ParsedSelections>,
    /// The selections on the query type.
    pub query_selections: Option<ParsedSelections>,
    /// The variables of the selections that come from arguments or fields.
    pub variables: Vec<SelectionSetVariable>,
    /// Resolvers that provide further variables, such as those that a function of the tenant computes.
    pub provider_resolvers: Vec<Arc<dyn VariablesResolver>>,
    /// What the query plans for the selections are attributed to.
    pub attribution: Option<ExecutionAttribution>,
}

/// Builds the required selection sets of a resolver. Both share the same variables resolvers.
///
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
