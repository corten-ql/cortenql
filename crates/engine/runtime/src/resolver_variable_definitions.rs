// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/ResolverVariableDefinitions.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;
use vd_engine_api::variable_definitions::VariableFromFieldDefinitions;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;

// Kotlin line 7
#[derive(Debug, Clone, PartialEq)]
pub struct ResolverVariableDefinitions {
    pub from_arguments: VariableFromArgumentDefinitions,
    pub from_object_fields: VariableFromFieldDefinitions,
    pub from_query_fields: VariableFromFieldDefinitions,
    pub from_function: Option<VariableFromFunctionDefinitions>,
}

impl ResolverVariableDefinitions {
    pub fn new(from_arguments: VariableFromArgumentDefinitions, from_object_fields: VariableFromFieldDefinitions, from_query_fields: VariableFromFieldDefinitions, from_function: Option<VariableFromFunctionDefinitions>) -> Self {
        Self { from_arguments, from_object_fields, from_query_fields, from_function }
    }
}

pub struct ResolverVariableDefinitions_Companion {
    pub empty: Inferred,
}

impl ResolverVariableDefinitions_Companion {
    pub fn new() -> Self {
        Self { empty: ResolverVariableDefinitions::new(VariableFromArgumentDefinitions::empty, VariableFromFieldDefinitions::empty, VariableFromFieldDefinitions::empty, None) }
    }
}
