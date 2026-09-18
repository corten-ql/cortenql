// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderFilter.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub trait ViaductSchemaBuilderFilter {
    fn filter_top_level_def(&self, source: TopLevelDef) -> bool { true }
    fn filter_extension(&self, source: Extension<KotlinAny, KotlinAny>) -> bool { true }
    fn filter_field(&self, source: Field) -> bool { true }
    fn filter_arg(&self, source: Arg) -> bool { true }
    fn filter_enum_value(&self, source: EnumValue) -> bool { true }
    fn filter_supertype(&self, source: ExtensionWithSupers<KotlinAny, KotlinAny>, supertype: Interface) -> bool { true }
    fn filter_member(&self, source: Extension<Union, Object>, member: Object) -> bool { true }
    fn filter_directive_location(&self, source: Directive, location: Location) -> bool { true }
    fn filter_applied_directive(&self, source: Def, applied_directive: AppliedDirective<KotlinAny>) -> bool { true }
    fn filter_extension_applied_directive(&self, source: Extension<KotlinAny, KotlinAny>, applied_directive: AppliedDirective<KotlinAny>) -> bool { true }
}
