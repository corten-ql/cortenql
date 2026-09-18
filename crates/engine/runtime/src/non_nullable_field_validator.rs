// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/NonNullableFieldValidator.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct NonNullableFieldValidator {

}

impl NonNullableFieldValidator {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validate(&self, parameters: ExecutionParameters, result: Option<KotlinAny>) {
        if result == None {
            if parameters.execution_step_info.is_non_null_type {
                let non_null_exception = NonNullableFieldWasNullException::new(parameters.execution_step_info, parameters.path);
                parameters.error_accumulator += NonNullableFieldWasNullError::new(non_null_exception);
                if parameters.execution_context.propagate_errors_on_non_null_contract_failure() {
                    todo!("map exception to Result at Kotlin line 29");
                };
            };
        };
    }
}
