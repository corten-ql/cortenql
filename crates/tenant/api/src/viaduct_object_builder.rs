// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ViaductObjectBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::grt::GRT;
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_framework_errors;

// Kotlin line 15
pub struct ViaductObjectBuilder<T> {
    pub context: InternalContext,
    pub graphql_type: GraphQLObjectType,
    grt_clazz: KClass<T>,
    underlying_wrapper: Inferred,
}

impl<T> ViaductObjectBuilder<T> {
    pub fn new(context: InternalContext, graphql_type: GraphQLObjectType, grt_clazz: KClass<T>) -> Self {
        Self { context, graphql_type, grt_clazz, underlying_wrapper: EODBuilderWrapper::new(graphql_type, context.global_id_codec) }
    }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> ViaductObjectBuilder<T> {
        let field_definition = self.graphql_type.get_field(name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 45"));
        let field_context = DynamicValueBuilderTypeChecker::FieldContext::new(field_definition, self.graphql_type);
        DynamicValueBuilderTypeChecker::new(self.context)::check_type(field_definition.type_, value, field_context);
        let unwrapped_type = GraphQLTypeUtil::unwrap_non_null(field_definition.type_);
        todo!("translate CallExpression at Kotlin line 50");
        return self;
    }

    fn is_viaduct_object_builder_value(&self, type_: GraphQLType, value: Option<KotlinAny>) -> bool {
        return todo!("translate IsExpression at Kotlin line 64") && DynamicValueBuilderTypeChecker::new(self.context)::is_valid_object_type(type_, value.graphql_type);
    }

    pub fn build(&self) -> T { todo!("translate CallExpression at Kotlin line 69") }

    fn build_in_framework_code(&self) -> T { self.grt_clazz.constructors.first().call(self.context, self.underlying_wrapper.get_engine_object_data()) }
}

pub struct ViaductObjectBuilder_Companion {

}

impl ViaductObjectBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn dynamic_builder_for<T>(&self, ctx: ExecutionContext, grt_clazz: KClass<T>) -> ViaductObjectBuilder<T> { dynamic_builder_for(ctx.internal, grt_clazz) }

    pub fn dynamic_builder_for<T>(&self, ctx: InternalContext, grt_clazz: KClass<T>) -> ViaductObjectBuilder<T> {
        let graphql_type = ctx.schema.schema.get_object_type(grt_clazz.simple_name);
        return ViaductObjectBuilder::new(ctx, graphql_type, grt_clazz);
    }
}
