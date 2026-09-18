// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaExtensions.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 14
pub fn gj_schema_key() -> Inferred { HMap::key::of("GJSchema".to_owned()) }

// Kotlin line 16
pub fn gj_schema_holder(value: Option<KotlinAny>) -> HMap { HMap::Builder::new()::put(gj_schema_key, value)::build() }

// Kotlin line 21
pub fn gj_def() -> GraphQLNamedSchemaElement { todo!("property initialization at Kotlin line 21") }

// Kotlin line 30
pub fn gj_def() -> GraphQLScalarType { todo!("property initialization at Kotlin line 30") }

// Kotlin line 34
pub fn gj_def() -> GraphQLEnumType { todo!("property initialization at Kotlin line 34") }

// Kotlin line 38
pub fn gj_def() -> GraphQLUnionType { todo!("property initialization at Kotlin line 38") }

// Kotlin line 42
pub fn gj_def() -> GraphQLInterfaceType { todo!("property initialization at Kotlin line 42") }

// Kotlin line 46
pub fn gj_def() -> GraphQLObjectType { todo!("property initialization at Kotlin line 46") }

// Kotlin line 50
pub fn gj_def() -> GraphQLInputObjectType { todo!("property initialization at Kotlin line 50") }

// Kotlin line 54
pub fn gj_def() -> GraphQLDirective { todo!("property initialization at Kotlin line 54") }
