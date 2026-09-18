// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/bootstrap/FieldAPIData.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
#[derive(Debug, Clone, PartialEq)]
pub struct FieldAPIData {
    pub resolver_class: String,
    pub resolver_base_class: String,
    pub return_type_name: Option<String>,
    pub has_arguments: bool,
    pub query_type_name: String,
}

impl FieldAPIData {
    pub fn new(resolver_class: String, resolver_base_class: String, return_type_name: Option<String>, has_arguments: bool, query_type_name: String) -> Self {
        Self { resolver_class, resolver_base_class, return_type_name, has_arguments, query_type_name }
    }
}

// Kotlin line 11
pub fn to_field_api_data(receiver: HashMap<String, Option<KotlinAny>>) -> FieldAPIData { FieldAPIData::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 14"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 15"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 16"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 17").unwrap_or_else(|| false), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 18")) }
