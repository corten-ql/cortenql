// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/spi/FieldResolverExecutor.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_selection_set::EngineSelectionSet;
use crate::required_selection_set::RequiredSelectionSet;
use crate::resolver_metadata::ResolverMetadata;
use crate::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 10
pub trait FieldResolverExecutor {
    fn object_selection_set(&self) -> Option<RequiredSelectionSet>;
    fn query_selection_set(&self) -> Option<RequiredSelectionSet>;
    fn argument_variables(&self) -> VariableFromArgumentDefinitions { VariableFromArgumentDefinitions::empty }
    fn object_field_variables(&self) -> VariableFromFieldDefinitions { VariableFromFieldDefinitions::empty }
    fn query_field_variables(&self) -> VariableFromFieldDefinitions { VariableFromFieldDefinitions::empty }
    fn variables_from_function_provider(&self) -> Option<VariableFromFunctionDefinitions> { None }
    fn is_selective(&self) -> bool;
    fn resolver_id(&self) -> String;
    fn metadata(&self) -> ResolverMetadata;
    fn is_batching(&self) -> bool;
    fn has_required_selection_sets(&self) -> Inferred { self.object_selection_set != None || self.query_selection_set != None }
    async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>>;
}

pub struct FieldResolverExecutor_Selector {
    pub arguments: HashMap<String, Option<KotlinAny>>,
    pub selections: Option<EngineSelectionSet>,
    pub sync_object_value_getter: Box<dyn Fn() -> Sync>,
    pub sync_query_value_getter: Box<dyn Fn() -> Sync>,
}

impl FieldResolverExecutor_Selector {
    pub fn new(arguments: HashMap<String, Option<KotlinAny>>, selections: Option<EngineSelectionSet>, sync_object_value_getter: Box<dyn Fn() -> Sync>, sync_query_value_getter: Box<dyn Fn() -> Sync>) -> Self {
        Self { arguments, selections, sync_object_value_getter, sync_query_value_getter }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 63") { return true };
        if todo!("translate IsExpression at Kotlin line 64") { return false };
        return todo!("translate BinaryExpression at Kotlin line 65") && self.arguments == other.arguments && self.selections == other.selections;
    }

    pub fn hash_code(&self) -> i32 { 31 * System::identity_hash_code(self.sync_object_value_getter) + self.arguments.hash_code() }
}
