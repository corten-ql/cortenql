// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/EODBuilderWrapper.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_object_data_builder::EngineObjectDataBuilder;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 24
pub struct EODBuilderWrapper {
    type_: GraphQLObjectType,
    global_id_codec: GlobalIDCodec,
    engine_object_data_builder: Inferred,
}

impl EODBuilderWrapper {
    pub fn new(type_: GraphQLObjectType, global_id_codec: GlobalIDCodec) -> Self {
        Self { type_, global_id_codec, engine_object_data_builder: EngineObjectDataBuilder::from(type_) }
    }

    pub fn get_engine_object_data(&self) -> Inferred { self.engine_object_data_builder.build() }

    pub fn put(&self, field_name: String, value: Option<KotlinAny>, alias: Option<String>) {
        let field = self.type_.get_field(field_name);
        let field_type = field.type_.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 56"));
        self.engine_object_data_builder.put(alias.unwrap_or_else(|| field_name), unwrap(field, field_type, value));
    }

    fn unwrap(&self, field: GraphQLFieldDefinition, field_type: GraphQLType, value: Option<KotlinAny>) -> Option<KotlinAny> {
        if value == None {
            if GraphQLTypeUtil::is_non_null(field_type) {
                todo!("map exception to Result at Kotlin line 70");
            };
            return None;
        };
        return todo!("translate WhenExpression at Kotlin line 77");
    }

    fn unwrap_enum(&self, value: KotlinAny) -> String {
        return todo!("translate WhenExpression at Kotlin line 93");
    }

    fn unwrap_global_id(&self, value: KotlinAny) -> String {
        let global_id = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 101");
        return self.global_id_codec.serialize(global_id.type_.name, global_id.internal_id);
    }

    fn unwrap_list(&self, field: GraphQLFieldDefinition, list_type: GraphQLList, value: KotlinAny) -> Vec<KotlinAny> {
        if todo!("translate IsExpression at Kotlin line 110") {
            todo!("map exception to Result at Kotlin line 111");
        };
        return value.todo!("translate CallExpression at Kotlin line 113");
    }

    fn unwrap_object(&self, expected_type: GraphQLCompositeType, value: KotlinAny) -> EngineObject {
        let engine_object = todo!("translate WhenExpression at Kotlin line 123");
        if engine_object != None {
            let actual_type_name = engine_object.type_.name;
            let valid = todo!("translate WhenExpression at Kotlin line 133");
            if !valid {
                todo!("map exception to Result at Kotlin line 143");
            };
        };
        return engine_object;
    }
}
