use std::sync::Arc;

use serde_json::json;
use viaduct_errors::throwable::Throwable;

use super::{failure, map};
use crate::api::execution_attribution::ExecutionAttribution;
use crate::api::required_selection_set::{RequiredSelectionSet, RequiredSelectionSets, UnboundVariablesException};
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::constant;
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

fn required(selections: &str, variable: Option<&str>) -> Result<RequiredSelectionSet, Throwable> {
    let resolvers = variable.map(|name| constant(map(json!({ name: 1 }))));
    RequiredSelectionSet::new(parse_selections("Query", selections).unwrap(), resolvers.into_iter().collect(), false)
}

#[test]
fn variables_must_be_bound() {
    required("x", None).unwrap();
    required("x(y: $var)", Some("var")).unwrap();
    let error = failure::<UnboundVariablesException>(required("x(y: $var)", None));
    assert_eq!(
        "Selections contain unresolvable variable references: [var]\nSelection set:\n{\n  x(y: $var)\n}",
        (*error).to_string()
    );
}
#[test]
fn variables_in_reachable_fragments_must_be_bound() {
    let text = "fragment Main on Query { ...Part } fragment Part on Query { ...Nested }
        fragment Nested on Query { x(y: $used) } fragment Unused on Query { x(y: $ignored) }";
    required(text, Some("used")).unwrap();
    let error = failure::<UnboundVariablesException>(required(text, None));
    assert!(error.to_string().contains("[used]"));
}
#[test]
fn instances_are_distinct() {
    let (first, second) = (required("x", None).unwrap(), required("x", None).unwrap());
    assert_ne!(first.id(), second.id());
    assert_ne!(first, second);
}
#[test]
fn defaults() {
    let required = required("x", None).unwrap();
    assert_eq!(Some(&ExecutionAttribution::default()), required.attribution());
    assert!(required.execution_condition().should_execute(None));
    let never = |_: Option<&dyn ViaductDataFetchingEnvironment>| false;
    let required = required.with_execution_condition(Arc::new(never));
    assert!(!required.execution_condition().should_execute(None));
}
#[test]
fn pairs() {
    let empty = RequiredSelectionSets::default();
    assert!(empty.object_selections.is_none() && empty.query_selections.is_none());
    let object_selections = Some(Arc::new(required("x", None).unwrap()));
    let pair = RequiredSelectionSets { object_selections, query_selections: None };
    assert_eq!(pair, pair.clone());
    assert_ne!(empty, pair);
}
