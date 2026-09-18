// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/ResolvedEngineObjectData.kt
use std::collections::{HashMap, HashSet};
use vd_shared_errors::unset_field_exception::UnsetFieldException;

// Kotlin line 6
pub struct ResolvedEngineObjectData {
    pub type_: GraphQLObjectType,
    data: HashMap<String, Option<KotlinAny>>,
}

impl ResolvedEngineObjectData {
    pub fn new(type_: GraphQLObjectType, data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { type_, data }
    }

    pub async fn fetch(&self, selection: String) -> Inferred { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Inferred { get_or_null(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> { self.data.keys }

    pub fn get_selections(&self) -> Vec<String> { self.data.keys }

    pub fn is_present(&self, selection: String) -> bool { self.data.contains_key(selection) }

    pub fn get(&self, selection: String) -> Option<KotlinAny> {
        if !is_present(selection) {
            todo!("map exception to Result at Kotlin line 31");
        };
        return self.data[selection];
    }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> { if is_present(selection) { self.data[selection] } else { None } }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 42") }
}

pub struct ResolvedEngineObjectData_Builder {
    pub type_: GraphQLObjectType,
    data: Inferred,
}

impl ResolvedEngineObjectData_Builder {
    pub fn new(type_: GraphQLObjectType) -> Self {
        Self { type_, data: HashMap::new() }
    }

    pub fn put(&self, selection: String, value: Option<KotlinAny>) -> Builder {
        self.data[selection] = value;
        return self;
    }

    pub fn build(&self) -> Inferred { ResolvedEngineObjectData::new(self.type_, self.data.to_map()) }
}
