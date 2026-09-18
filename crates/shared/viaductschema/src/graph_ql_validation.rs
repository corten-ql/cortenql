// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/extensions/GraphQLValidation.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::to_registry::TypeDefinitionRegistryOptions;
use crate::to_registry::to_registry;

// Kotlin line 14
pub fn graphql_validate(schema: ViaductSchema) -> Vec<GraphQLError> {
    let registry = schema.to_registry(TypeDefinitionRegistryOptions::no_stubs);
    registry.add_schema_definition(schema);
    return SchemaTypeChecker::new()::check_type_registry(registry.read_only(), RuntimeWiring::mocked_wiring);
}

// Kotlin line 28
fn add_schema_definition(receiver: TypeDefinitionRegistry, schema: ViaductSchema) {
    let operation_types = todo!("translate CallExpression at Kotlin line 30");
    if operation_types.is_not_empty() {
        add(SchemaDefinition::new_schema_definition()::operation_type_definitions(operation_types)::build());
    };
}

// Kotlin line 45
fn operation_type(operation: String, type_name: String) -> OperationTypeDefinition { OperationTypeDefinition::new_operation_type_definition()::name(operation)::type_name(TypeName::new(type_name))::build() }
