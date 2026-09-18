// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/runtime/dfe/ViaductDataFetchingEnvironment.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;

// Kotlin line 8
pub trait ViaductDataFetchingEnvironment {
    fn engine_execution_context(&self) -> EngineExecutionContext;
    fn field_selection(&self) -> FieldSelection { self.engine_execution_context.field_scope.todo!("translate CallExpression at Kotlin line 35") }
}

// Kotlin line 40
#[derive(Debug, Clone, PartialEq)]
pub struct FieldSelection {
    pub selections: Vec<Selection<KotlinAny>>,
    pub fragments: HashMap<String, FragmentDefinition>,
    pub variables: HashMap<String, Option<KotlinAny>>,
}

impl FieldSelection {
    pub fn new(selections: Vec<Selection<KotlinAny>>, fragments: HashMap<String, FragmentDefinition>, variables: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { selections, fragments, variables }
    }
}

// Kotlin line 46
pub fn require_viaduct_data_fetching_environment(receiver: DataFetchingEnvironment) -> ViaductDataFetchingEnvironment { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 51").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 52"))) }

// Kotlin line 54
pub fn engine_execution_context() -> EngineExecutionContext { todo!("property initialization at Kotlin line 54") }
