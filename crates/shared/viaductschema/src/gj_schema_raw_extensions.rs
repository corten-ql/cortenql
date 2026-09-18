// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaRawExtensions.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use vd_shared_utils::h_map::HMap;

// Kotlin line 19
pub fn gj_schema_raw_key() -> Inferred { HMap::key::of("GJSchemaRaw".to_owned()) }

// Kotlin line 25
pub fn gj_schema_raw_holder(value: Option<KotlinAny>) -> HMap { HMap::Builder::new()::put(gj_schema_raw_key, value)::build() }

// Kotlin line 30
pub fn gjr_def() -> DirectiveDefinition { todo!("property initialization at Kotlin line 30") }

// Kotlin line 34
pub fn gjr_def() -> ScalarTypeDefinition { todo!("property initialization at Kotlin line 34") }

// Kotlin line 38
pub fn gjr_extension_defs() -> Vec<ScalarTypeExtensionDefinition> { todo!("property initialization at Kotlin line 38") }

// Kotlin line 43
pub fn gjr_def() -> EnumTypeDefinition { todo!("property initialization at Kotlin line 43") }

// Kotlin line 47
pub fn gjr_extension_defs() -> Vec<EnumTypeExtensionDefinition> { todo!("property initialization at Kotlin line 47") }

// Kotlin line 52
pub fn gjr_def() -> UnionTypeDefinition { todo!("property initialization at Kotlin line 52") }

// Kotlin line 56
pub fn gjr_extension_defs() -> Vec<UnionTypeExtensionDefinition> { todo!("property initialization at Kotlin line 56") }

// Kotlin line 61
pub fn gjr_def() -> InterfaceTypeDefinition { todo!("property initialization at Kotlin line 61") }

// Kotlin line 65
pub fn gjr_extension_defs() -> Vec<InterfaceTypeExtensionDefinition> { todo!("property initialization at Kotlin line 65") }

// Kotlin line 70
pub fn gjr_def() -> ObjectTypeDefinition { todo!("property initialization at Kotlin line 70") }

// Kotlin line 74
pub fn gjr_extension_defs() -> Vec<ObjectTypeExtensionDefinition> { todo!("property initialization at Kotlin line 74") }

// Kotlin line 79
pub fn gjr_def() -> InputObjectTypeDefinition { todo!("property initialization at Kotlin line 79") }

// Kotlin line 83
pub fn gjr_extension_defs() -> Vec<InputObjectTypeExtensionDefinition> { todo!("property initialization at Kotlin line 83") }
