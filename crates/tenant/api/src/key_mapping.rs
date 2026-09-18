// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/KeyMapping.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 7
#[derive(Debug, Clone, PartialEq)]
pub struct KeyMapping {
    pub from_type: KeyType,
    pub to_type: KeyType,
}

impl KeyMapping {
    pub fn new(from_type: KeyType, to_type: KeyType) -> Self {
        Self { from_type, to_type }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyMapping_KeyType {
    Selection,
    FieldName
}

pub trait KeyMapping_Map {
    fn forward(&self, key: String) -> Vec<String>;
    fn invert(&self, key: String) -> Vec<String>;
}

pub struct KeyMapping_Map_Identity {

}

impl KeyMapping_Map_Identity {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn forward(&self, key: String) -> Vec<String> { vec![key] }

    pub fn invert(&self, key: String) -> Vec<String> { vec![key] }
}

pub struct KeyMapping_Map_Companion {

}

impl KeyMapping_Map_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_maps(&self, forward: KMap<String, Vec<String>>, inverse: KMap<String, Vec<String>>) -> HashMap { todo!("translate ObjectLiteralExpression at Kotlin line 48") }
}

pub struct KeyMapping_Companion {
    pub selection_to_selection: Inferred,
    pub field_name_to_selection: Inferred,
    pub field_name_to_field_name: Inferred,
}

impl KeyMapping_Companion {
    pub fn new() -> Self {
        Self { selection_to_selection: KeyMapping::new(KeyType::selection, KeyType::selection), field_name_to_selection: KeyMapping::new(KeyType::field_name, KeyType::selection), field_name_to_field_name: KeyMapping::new(KeyType::field_name, KeyType::field_name) }
    }

    pub fn default_key_mapping(&self, selection_set: Option<EngineSelectionSet>) -> KeyMapping { if selection_set != None {
        self.selection_to_selection;
    } else {
        self.field_name_to_field_name;
    } }

    pub fn map(&self, key_mapping: KeyMapping, selection_set: Option<EngineSelectionSet>) -> HashMap { if key_mapping.from_type == key_mapping.to_type {
        Map::identity;
    } else {
        let selection_name_to_field_name = require_not_null(selection_set).selections().todo!("translate CallExpression at Kotlin line 86");
        if key_mapping.from_type == KeyType::field_name && key_mapping.to_type == KeyType::selection {
            let forward_map = selection_name_to_field_name.group_by(todo!("translate LambdaExpression at Kotlin line 89"), todo!("translate LambdaExpression at Kotlin line 89"));
            let inverse_map = selection_name_to_field_name.group_by(todo!("translate LambdaExpression at Kotlin line 90"), todo!("translate LambdaExpression at Kotlin line 90"));
            Map::from_maps(forward_map, inverse_map);
        } else { if key_mapping.from_type == KeyType::selection && key_mapping.to_type == KeyType::field_name {
            let forward_map = selection_name_to_field_name.group_by(todo!("translate LambdaExpression at Kotlin line 93"), todo!("translate LambdaExpression at Kotlin line 93"));
            let inverse_map = selection_name_to_field_name.group_by(todo!("translate LambdaExpression at Kotlin line 94"), todo!("translate LambdaExpression at Kotlin line 94"));
            Map::from_maps(forward_map, inverse_map);
        } else {
            todo!("map exception to Result at Kotlin line 97");
        } };
    } }
}
