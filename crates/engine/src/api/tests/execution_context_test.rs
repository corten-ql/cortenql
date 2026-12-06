use std::sync::Arc;

use apollo_compiler::ast::Definition;
use serde_json::json;
use viaduct_errors::throwable::{IllegalStateException, MessageException, Throwable};
use viaduct_graphql::parsed_selections::FragmentDefinitions;

use super::stubs::{context, selections, StubContext, StubEnvironment};
use super::{failure, map};
use crate::api::batch_execution_context::invocation_context_for;
use crate::api::document_parser::parse_document;
use crate::api::engine_execution_context::{EngineExecutionContext, FieldExecutionScope};
use crate::api::node_resolver_executor::NodeSelector;
use crate::api::query_plan_execution_condition::{AlwaysExecute, QueryPlanExecutionCondition};
use crate::api::resolver_metadata::ResolverType;
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;

fn node(id: &str) -> NodeSelector {
    NodeSelector { id: id.into(), selections: selections("id") }
}

#[test]
fn outside_a_batch_the_context_is_its_own_invocation_context() {
    let context = context();
    assert!(Arc::ptr_eq(&context, &invocation_context_for(&context, &node("a")).unwrap()));
}
#[test]
fn a_batch_selects_the_invocation_context() {
    let (first, second) = (context(), context());
    let missing = Throwable::from(IllegalStateException("Selector was never captured".into()));
    let find = {
        let (first, second, missing) = (first.clone(), second.clone(), missing.clone());
        move |id: &str| match id {
            "a" => Ok(first.clone()),
            "b" => Ok(second.clone()),
            _ => Err(missing.clone()),
        }
    };
    let batch: Arc<dyn EngineExecutionContext> =
        Arc::new(StubContext { batch: Some(Box::new(find)), ..StubContext::default() });
    assert!(Arc::ptr_eq(&first, &invocation_context_for(&batch, &node("a")).unwrap()));
    assert!(Arc::ptr_eq(&second, &invocation_context_for(&batch, &node("b")).unwrap()));
    assert_eq!(Some(missing), invocation_context_for(&batch, &node("c")).err());
}
#[test]
fn owned_selections_are_not_available_by_default() {
    let result = context().project_owned_selections(&selections("id"), ResolverType::Node);
    failure::<MessageException>(result);
}

#[test]
fn field_selection_combines_merged_fields_with_the_scope() {
    let document = parse_document(
        "query { item { ...ItemFields } item { name } }
         fragment ItemFields on Item { detail }",
    )
    .unwrap();
    let Definition::OperationDefinition(operation) = &document.definitions[0] else { panic!() };
    let merged_field: Vec<_> = operation.selection_set.iter().map(|s| s.as_field().unwrap().clone()).collect();
    let scope = FieldExecutionScope {
        fragments: Arc::new(FragmentDefinitions::of_document(&document)),
        variables: Arc::new(map(json!({ "limit": 5, "filter": null }))),
        ..FieldExecutionScope::default()
    };
    let context = Arc::new(StubContext { scope: scope.clone(), batch: None });
    let selection = StubEnvironment { context, merged_field: merged_field.clone() }.field_selection();
    assert_eq!(merged_field, selection.selections);
    assert!(Arc::ptr_eq(&scope.fragments, &selection.fragments));
    assert!(Arc::ptr_eq(&scope.variables, &selection.variables));
}

#[test]
fn execution_conditions() {
    let environment = StubEnvironment { context: context(), merged_field: Vec::new() };
    let only_for_fields = |environment: Option<&dyn ViaductDataFetchingEnvironment>| environment.is_some();
    assert!(AlwaysExecute.should_execute(None));
    assert!(AlwaysExecute.should_execute(Some(&environment)));
    assert!(!only_for_fields.should_execute(None));
    assert!(only_for_fields.should_execute(Some(&environment)));
}
