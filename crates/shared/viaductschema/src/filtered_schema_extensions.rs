// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/FilteredSchemaExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::h_map::HMap;

// Kotlin line 5
pub fn filtered_schema_key() -> Inferred { HMap::key::of("FilteredSchema".to_owned()) }

// Kotlin line 17
pub fn filtered_schema_holder(value: Option<KotlinAny>) -> HMap { HMap::Builder::new()::put(filtered_schema_key, value)::build() }

// Kotlin line 22
pub fn unfiltered_def() -> Def { todo!("property initialization at Kotlin line 22") }

// Kotlin line 26
pub fn unfiltered_def_or_null(receiver: Def) -> Option<Def> { todo!("translate TryExpression at Kotlin line 27") }

// Kotlin line 33
pub fn unfiltered_def() -> Directive { todo!("property initialization at Kotlin line 33") }

// Kotlin line 37
pub fn unfiltered_def() -> Scalar { todo!("property initialization at Kotlin line 37") }

// Kotlin line 41
pub fn unfiltered_def() -> Enum { todo!("property initialization at Kotlin line 41") }

// Kotlin line 45
pub fn unfiltered_def() -> Union { todo!("property initialization at Kotlin line 45") }

// Kotlin line 49
pub fn unfiltered_def() -> Interface { todo!("property initialization at Kotlin line 49") }

// Kotlin line 53
pub fn unfiltered_def() -> Object { todo!("property initialization at Kotlin line 53") }

// Kotlin line 57
pub fn unfiltered_def() -> Input { todo!("property initialization at Kotlin line 57") }
