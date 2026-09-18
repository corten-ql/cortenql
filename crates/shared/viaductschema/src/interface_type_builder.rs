// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/InterfaceTypeBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub trait InterfaceTypeBuilder {
    fn name(&self) -> String;
    fn interfaces(&self) -> Inferred { vec![] }
    fn fields(&self) -> Inferred { vec![] }
    fn add_interface(&self, interface_type_name: String) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 14") }
    fn add_field(&self, field: OutputFieldBuilder) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 19") }
    fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 25") }
    fn description(&self, description: Option<String>) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 30") }
    fn source_location(&self, source_location: Option<SourceLocation>) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 35") }
    fn put<T>(&self, key: Key<T>, value: T) -> InterfaceTypeBuilder { todo!("translate CallExpression at Kotlin line 43") }
}
