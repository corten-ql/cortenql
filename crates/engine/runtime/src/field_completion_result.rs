// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/FieldCompletionResult.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct FieldCompletionResult {
    pub value: Option<KotlinAny>,
    pub is_nullable_field: bool,
    pub work: Work,
}

impl FieldCompletionResult {
    pub fn new(value: Option<KotlinAny>, is_nullable_field: bool, work: Work) -> Self {
        Self { value, is_nullable_field, work }
    }
}

pub struct FieldCompletionResult_ScalarResult {
    pub scalar_value: Option<KotlinAny>,
    pub is_nullable_field: bool,
}

impl FieldCompletionResult_ScalarResult {
    pub fn new(scalar_value: Option<KotlinAny>, is_nullable_field: bool) -> Self {
        Self { scalar_value, is_nullable_field }
    }
}

pub struct FieldCompletionResult_EnumResult {
    pub enum_value: Option<String>,
    pub is_nullable_field: bool,
}

impl FieldCompletionResult_EnumResult {
    pub fn new(enum_value: Option<String>, is_nullable_field: bool) -> Self {
        Self { enum_value, is_nullable_field }
    }
}

pub struct FieldCompletionResult_NullResult {
    pub is_nullable_field: bool,
}

impl FieldCompletionResult_NullResult {
    pub fn new(is_nullable_field: bool) -> Self {
        Self { is_nullable_field }
    }
}

pub struct FieldCompletionResult_ListResult {
    pub list_value: Option<KotlinAny>,
    pub items: Vec<FieldCompletionResult>,
    pub is_nullable_field: bool,
}

impl FieldCompletionResult_ListResult {
    pub fn new(list_value: Option<KotlinAny>, items: Vec<FieldCompletionResult>, is_nullable_field: bool) -> Self {
        Self { list_value, items, is_nullable_field }
    }
}

pub struct FieldCompletionResult_ObjectResult {
    pub object_value: HashMap<String, Option<KotlinAny>>,
    pub is_nullable_field: bool,
    pub work: Work,
}

impl FieldCompletionResult_ObjectResult {
    pub fn new(object_value: HashMap<String, Option<KotlinAny>>, is_nullable_field: bool, work: Work) -> Self {
        Self { object_value, is_nullable_field, work }
    }
}

pub struct FieldCompletionResult_Companion {

}

impl FieldCompletionResult_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scalar(&self, value: Option<KotlinAny>, execution_parameters: ExecutionParameters) -> ScalarResult { ScalarResult::new(value, is_nullable_field(execution_parameters)) }

    pub fn enum_(&self, value: Option<String>, execution_parameters: ExecutionParameters) -> EnumResult { EnumResult::new(value, is_nullable_field(execution_parameters)) }

    pub fn null_value(&self, execution_parameters: ExecutionParameters) -> NullResult { NullResult::new(is_nullable_field(execution_parameters)) }

    pub fn list(&self, value: Option<KotlinAny>, items: Vec<FieldCompletionResult>, execution_parameters: ExecutionParameters) -> ListResult { ListResult::new(value, items, is_nullable_field(execution_parameters)) }

    pub fn obj(&self, value: HashMap<String, Option<KotlinAny>>, execution_parameters: ExecutionParameters, work: Work) -> ObjectResult { ObjectResult::new(value, is_nullable_field(execution_parameters), work) }

    fn is_nullable_field(&self, execution_parameters: ExecutionParameters) -> bool {
        return !execution_parameters.execution_step_info.is_non_null_type;
    }
}
