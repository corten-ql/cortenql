// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/InterfaceTypeExtensionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub trait InterfaceTypeExtensionBuilder {
    fn name(&self) -> String;
    fn interfaces(&self) -> Inferred { vec![] }
    fn fields(&self) -> Inferred { vec![] }
    fn add_interface(&self, interface_type_name: String) -> InterfaceTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 13") }
    fn add_field(&self, field: OutputFieldBuilder) -> InterfaceTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 18") }
    fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) -> InterfaceTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 24") }
    fn source_location(&self, source_location: Option<SourceLocation>) -> InterfaceTypeExtensionBuilder { todo!("translate CallExpression at Kotlin line 29") }
}
