mod dispatcher_registry_factory_test;
mod execution_registry_config_source_collector_test;
mod executor_validators_test;
mod missing_resolver_validator_test;
mod module_config_bootstrapper_test;
mod module_resolvers_test;
mod required_selection_set_graph_test;
mod required_selections_validators_test;
mod type_compatibility_test;
mod validator_test;
mod variable_validators_test;

use std::sync::Arc;

use futures_util::future::BoxFuture;
use serde_json::json;
use vd_engine_api::checker_executor::{CheckerExecutor, CheckerSelectionSets, CheckerType};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::SyncEngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::field_resolver_executor::{FieldResolverExecutor, FieldResults, FieldSelector};
use vd_engine_api::node_resolver_executor::{NodeResolverExecutor, NodeResults, NodeSelector};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::selections_parser::parse_selections;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::viaduct_resolver_instrumentation::ResolverInstrumentationContext;
use vd_engine_api::JsonMap;
use vd_shared_bootstrap::execution_registry::{FieldEntryConfig, NodeEntryConfig};
use vd_shared_errors::throwable::Throwable;

use super::TypeOrFieldCoordinate;
use crate::dispatcher::RequiredSelectionSetRegistry;
use crate::tests::mock_registry::MockRegistry;

type Variables = Vec<Arc<dyn VariablesResolver>>;

/// The coordinate written as `Type.field` or `Type`.
fn at(coordinate: &str) -> TypeOrFieldCoordinate {
    match coordinate.split_once('.') {
        Some((type_name, field_name)) => TypeOrFieldCoordinate::field(type_name, field_name),
        None => TypeOrFieldCoordinate::of_type(coordinate),
    }
}

fn required_with(
    type_name: &str,
    selections: &str,
    variables: Variables,
    for_checker: bool,
) -> Arc<RequiredSelectionSet> {
    let selections = parse_selections(type_name, selections).unwrap();
    Arc::new(RequiredSelectionSet::new(selections, variables, for_checker).unwrap())
}

/// A resolver or a node resolver that is never run.
#[derive(Clone)]
struct TestResolver {
    id: String,
    metadata: ResolverMetadata,
    object: Option<Arc<RequiredSelectionSet>>,
    query: Option<Arc<RequiredSelectionSet>>,
    is_selective: bool,
    is_batching: bool,
}
impl TestResolver {
    fn new(id: &str) -> Self {
        let metadata = ResolverMetadata::for_mock(id);
        Self { id: id.into(), metadata, object: None, query: None, is_selective: false, is_batching: false }
    }
    /// With object selections on the type of the field.
    fn requiring(id: &str, selections: &str) -> Self {
        let object = required_with(id.split('.').next().unwrap(), selections, vec![], false);
        Self { object: Some(object), ..Self::new(id) }
    }
}
impl FieldResolverExecutor for TestResolver {
    fn object_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.object.as_ref()
    }
    fn query_selection_set(&self) -> Option<&Arc<RequiredSelectionSet>> {
        self.query.as_ref()
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolver_id(&self) -> &str {
        &self.id
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.is_batching
    }
    fn batch_resolve<'a>(
        &'a self,
        _: &'a [Arc<FieldSelector>],
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<FieldResults, Throwable>> {
        unreachable!("only validated")
    }
}
impl NodeResolverExecutor for TestResolver {
    fn type_name(&self) -> &str {
        &self.id
    }
    fn metadata(&self) -> &ResolverMetadata {
        &self.metadata
    }
    fn is_batching(&self) -> bool {
        self.is_batching
    }
    fn is_selective(&self) -> bool {
        self.is_selective
    }
    fn resolve<'a>(
        &'a self,
        _: &'a [NodeSelector],
        _: &'a Arc<dyn EngineExecutionContext>,
        _: Option<&'a ResolverInstrumentationContext>,
    ) -> BoxFuture<'a, Result<NodeResults, Throwable>> {
        unreachable!("only validated")
    }
}

/// A checker that is never run.
#[derive(Default)]
struct TestChecker(CheckerSelectionSets);
impl TestChecker {
    /// The required selections as key, type and selections.
    fn requiring(required: &[(&str, &str, &str)]) -> Self {
        let sets = required.iter().map(|(key, type_name, selections)| {
            (key.to_string(), Some(required_with(type_name, selections, vec![], true)))
        });
        Self(sets.collect())
    }
}
impl CheckerExecutor for TestChecker {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.0
    }
    fn execute<'a>(
        &'a self,
        _: &'a JsonMap,
        _: &'a apollo_compiler::collections::IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        _: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult, Throwable>> {
        unreachable!("only validated")
    }
}

fn registry(mock: MockRegistry) -> Arc<dyn RequiredSelectionSetRegistry> {
    Arc::new(mock)
}

fn field_entry(type_name: &str, field_name: &str, class: &str) -> FieldEntryConfig {
    FieldEntryConfig {
        type_name: type_name.into(),
        field_name: field_name.into(),
        is_batching: false,
        is_selective: false,
        attribution: format!("{type_name}.{field_name}"),
        object_selections: None,
        query_selections: None,
        tenant_api_data: crate::tests::map(json!({ "resolverClass": class })),
    }
}
fn node_entry(type_name: &str, class: &str) -> NodeEntryConfig {
    NodeEntryConfig {
        type_name: type_name.into(),
        is_batching: false,
        is_selective: false,
        attribution: type_name.into(),
        tenant_api_data: crate::tests::map(json!({ "resolverClass": class })),
    }
}

#[track_caller]
fn assert_contains(text: &impl ToString, parts: &[&str]) {
    let text = text.to_string();
    for part in parts {
        assert!(text.contains(part), "no {part:?} in {text:?}");
    }
}

fn schema(sdl: &str) -> EngineSchema {
    crate::tests::schema(sdl)
}
