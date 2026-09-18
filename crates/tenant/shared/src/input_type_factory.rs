// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/InputTypeFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 13
pub struct InputTypeFactory {

}

impl InputTypeFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn arguments_input_type(&self, name: String, type_name: String, field_name: String, schema: EngineSchema) -> GraphQLInputObjectType {
        let type_ = todo!("translate CallExpression at Kotlin line 37");
        todo!("translate CallExpression at Kotlin line 40");
        let field = todo!("translate CallExpression at Kotlin line 43");
        return build_arguments_input_type(name, type_name, field, schema);
    }

    fn build_arguments_input_type(&self, name: String, type_name: String, field: GraphQLFieldDefinition, schema: EngineSchema) -> GraphQLInputObjectType {
        let fields = field.arguments.todo!("translate CallExpression at Kotlin line 55");
        todo!("translate CallExpression at Kotlin line 70");
        return GraphQLInputObjectType::Builder::new()::name(name)::fields(fields)::build();
    }

    pub fn copy_default_value(&self, default_value: InputValueWithState, builder: Builder, argument_name: String) {
        todo!("translate WhenExpression at Kotlin line 84");
    }

    pub fn input_object_input_type(&self, name: String, schema: EngineSchema) -> GraphQLInputObjectType {
        let result = todo!("translate CallExpression at Kotlin line 106");
        return todo!("translate CallExpression at Kotlin line 109");
    }
}
