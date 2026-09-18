// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/SyncProxyEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 7
pub struct SyncProxyEngineObjectData {
    pub type_: GraphQLObjectType,
    data: HashMap<String, Option<KotlinAny>>,
    error_message_template: Option<String>,
    conditionally_excluded_result_keys: HashSet<String>,
}

impl SyncProxyEngineObjectData {
    pub fn new(type_: GraphQLObjectType, data: HashMap<String, Option<KotlinAny>>, error_message_template: Option<String>, conditionally_excluded_result_keys: HashSet<String>) -> Self {
        Self { type_, data, error_message_template, conditionally_excluded_result_keys }
    }

    pub async fn fetch(&self, selection: String) -> Inferred { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Inferred { get_or_null(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> { get_selections() }

    pub fn get_selections(&self) -> Vec<String> { self.data.keys }

    pub fn is_present(&self, selection: String) -> bool { self.data.contains_key(selection) || todo!("translate BinaryExpression at Kotlin line 38") }

    pub fn get(&self, selection: String) -> Option<KotlinAny> {
        if !is_present(selection) {
            let message = self.error_message_template.unwrap_or_else(|| todo!("translate StringTemplateExpression at Kotlin line 43"));
            todo!("map exception to Result at Kotlin line 44");
        };
        let value = self.data[selection];
        if todo!("translate IsExpression at Kotlin line 51") {
            todo!("map exception to Result at Kotlin line 52");
        };
        return value;
    }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> {
        if !is_present(selection) { return None };
        let value = self.data[selection];
        if todo!("translate IsExpression at Kotlin line 60") {
            todo!("map exception to Result at Kotlin line 61");
        };
        return value;
    }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 66") }
}
