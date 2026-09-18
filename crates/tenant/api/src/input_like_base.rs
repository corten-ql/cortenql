// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/InputLikeBase.kt
use std::collections::{HashMap, HashSet};
use crate::input_like::FieldPresenceProbe;
use crate::input_like::InputLike;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_mapping::gj_value_conv::GJValueConv;
use vd_shared_mapping::ir::IR;
use vd_tenant_shared::input_data_validator::InputDataValidator;

// Kotlin line 23
pub struct InputLikeBase {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
}

impl InputLikeBase {
    pub fn new() -> Self {
        Self { context: todo!("derive property at Kotlin line 29"), input_data: todo!("derive property at Kotlin line 30"), graph_ql_input_object_type: todo!("derive property at Kotlin line 31") }
    }

    pub fn validate_input_data_and_throw_as_framework_error(&self) {
        todo!("translate TryExpression at Kotlin line 35");
    }

    pub fn is_field_present(&self, field_name: String) -> bool { self.input_data.contains_key(field_name) || todo!("translate SafeQualifiedExpression at Kotlin line 44") == true }

    pub fn get<T>(&self, field_name: String) -> T { todo!("translate CallExpression at Kotlin line 47") }

    fn read_field_value<T>(&self, field_name: String) -> T {
        let field_definition = self.graph_ql_input_object_type.get_field(field_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 56"));
        let ir_value: Value = if self.input_data.contains_key(field_name) {
            let conv = EngineValueConv::new(self.context.schema, field_definition.type_, None);
            conv(self.input_data[field_name]);
        } else { if field_definition.has_set_default_value() {
            default_value_to_ir(field_definition.input_field_default_value, field_definition.type_, self.context.schema);
        } else {
            IR::value::null;
        } };
        let grt_conv = self.context.grt_conv_factory.create_for_input_field(self.context, field_definition);
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 70");
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        return if todo!("translate BinaryExpression at Kotlin line 74") {
            true;
        } else { if todo!("translate IsExpression at Kotlin line 76") {
            self.input_data == other.input_data;
        } else {
            false;
        } };
    }

    pub fn hash_code(&self) -> i32 {
        return self.input_data.hash_code();
    }
}

pub struct InputLikeBase_Builder {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
}

impl InputLikeBase_Builder {
    pub fn new() -> Self {
        Self { context: todo!("derive property at Kotlin line 88"), input_data: todo!("derive property at Kotlin line 89"), graph_ql_input_object_type: todo!("derive property at Kotlin line 90") }
    }

    pub fn put(&self, field_name: String, value: Option<KotlinAny>) -> Inferred { todo!("translate CallExpression at Kotlin line 95") }

    fn write_field_value(&self, field_name: String, value: Option<KotlinAny>) {
        let field = self.graph_ql_input_object_type.get_field(field_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 106"));
        let conv = todo!("translate BinaryExpression at Kotlin line 107");
        self.input_data.put(field_name, conv(value));
    }

    pub fn validate_input_data_and_throw_as_tenant_error(&self) {
        todo!("translate TryExpression at Kotlin line 113");
    }
}

// Kotlin line 122
pub fn default_value_to_ir(default: InputValueWithState, type_: GraphQLInputType, schema: EngineSchema) -> Value { if default.is_literal {
    GJValueConv_type::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 128"));
} else {
    let value = ValuesResolver::value_to_internal_value(default, type_, GraphQLContext::get_default(), Locale::get_default());
    EngineValueConv_schema_type_null::new(value);
} }
