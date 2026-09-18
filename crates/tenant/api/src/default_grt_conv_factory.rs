// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/DefaultGRTConvFactory.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::composite_output::CompositeOutput;
use crate::enum_::Enum;
use crate::input::Input;
use crate::node_object::NodeCompositeOutput;
use crate::object::Object;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::coordinate::gj;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::conv_memo::ConvMemo;
use vd_shared_mapping::ir::IR;

// Kotlin line 32
pub struct DefaultGRTConvFactory {

}

impl DefaultGRTConvFactory {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, internal_ctx: InternalContext, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, key_mapping: Option<KeyMapping>) -> Conv<Option<KotlinAny>, Value> { Builder::new(internal_ctx, key_mapping.unwrap_or_else(|| KeyMapping::default_key_mapping(selection_set)))::build(type_, None, selection_set) }

    pub fn create_for_input_field(&self, internal_ctx: InternalContext, field: GraphQLInputObjectField) -> Conv<Option<KotlinAny>, Value> { Builder::new(internal_ctx, KeyMapping::field_name_to_field_name)::build(field.type_, InputParentContext::new(field), None) }

    pub fn create_for_output_field(&self, internal_ctx: InternalContext, field: GraphQLFieldDefinition, parent_type: GraphQLCompositeType, selection_set: Option<EngineSelectionSet>, key_mapping: Option<KeyMapping>) -> Conv<Option<KotlinAny>, Value> { Builder::new(internal_ctx, key_mapping.unwrap_or_else(|| KeyMapping::default_key_mapping(selection_set)))::build(field.type_, OutputParentContext::new(parent_type, field), selection_set) }

    pub fn abstract_grt(&self, impls: HashMap<String, Conv<Object, Object>>) -> Conv<CompositeOutput, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 102"), todo!("translate LambdaExpression at Kotlin line 107")) }

    pub fn object_grt<OutputGRT>(&self, ctx: InternalContext, type_: Type<OutputGRT>, engine_object_data_conv: Conv<Sync, Object>) -> Conv<OutputGRT, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 119"), todo!("translate LambdaExpression at Kotlin line 126")) }

    pub fn input_grt<InputGRT>(&self, ctx: InternalContext, type_: Type<InputGRT>, graph_ql_type: GraphQLInputObjectType, map_conv: Conv<HashMap<String, Option<KotlinAny>>, Object>) -> Conv<InputGRT, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 139"), todo!("translate LambdaExpression at Kotlin line 143")) }

    pub fn enum_grt<EnumGRT>(&self, type_: Type<EnumGRT>) -> Conv<EnumGRT, String> { Conv::new(todo!("translate LambdaExpression at Kotlin line 156"), todo!("translate LambdaExpression at Kotlin line 160")) }

    fn global_idgrt(&self, ctx: InternalContext) -> Conv<GlobalID<KotlinAny>, String> { Conv::new(todo!("translate LambdaExpression at Kotlin line 168"), todo!("translate LambdaExpression at Kotlin line 169")) }
}

pub trait DefaultGRTConvFactory_ParentContext {

}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultGRTConvFactory_OutputParentContext {
    pub parent_type: GraphQLCompositeType,
    pub parent_field: GraphQLFieldDefinition,
}

impl DefaultGRTConvFactory_OutputParentContext {
    pub fn new(parent_type: GraphQLCompositeType, parent_field: GraphQLFieldDefinition) -> Self {
        Self { parent_type, parent_field }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultGRTConvFactory_InputParentContext {
    pub parent_field: GraphQLInputObjectField,
}

impl DefaultGRTConvFactory_InputParentContext {
    pub fn new(parent_field: GraphQLInputObjectField) -> Self {
        Self { parent_field }
    }
}

pub struct DefaultGRTConvFactory_None {

}

impl DefaultGRTConvFactory_None {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DefaultGRTConvFactory_Builder {
    pub internal_context: InternalContext,
    pub key_mapping: KeyMapping,
    grt_memo: Inferred,
    engine_value_memo: Inferred,
}

impl DefaultGRTConvFactory_Builder {
    pub fn new(internal_context: InternalContext, key_mapping: KeyMapping) -> Self {
        Self { internal_context, key_mapping, grt_memo: ConvMemo::new(), engine_value_memo: ConvMemo::new() }
    }

    pub fn build(&self, type_: GraphQLType, parent_context: ParentContext, selection_set: Option<EngineSelectionSet>) -> Conv<Option<KotlinAny>, Value> { mk(Ctx::new(type_, parent_context, selection_set)).todo!("translate CallExpression at Kotlin line 236") }

    fn mk(&self, ctx: Ctx) -> Conv<Option<KotlinAny>, Value> {
        let conv = todo!("translate WhenExpression at Kotlin line 255");
        return if ctx.is_nullable {
            EngineValueConv::nullable(conv.as_any_conv);
        } else {
            conv.as_any_conv;
        };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefaultGRTConvFactory_Builder_Ctx {
    pub type_: GraphQLType,
    pub is_nullable: bool,
    pub parent_context: ParentContext,
    pub selection_set: Option<EngineSelectionSet>,
    pub wrap_gr_ts: bool,
}

impl DefaultGRTConvFactory_Builder_Ctx {
    pub fn new(type_: GraphQLType, is_nullable: bool, parent_context: ParentContext, selection_set: Option<EngineSelectionSet>, wrap_gr_ts: bool) -> Self {
        Self { type_, is_nullable, parent_context, selection_set, wrap_gr_ts }
    }

    pub fn push(&self, type_: GraphQLType, is_nullable: bool) -> Ctx { copy(type_, is_nullable, self.wrap_gr_ts) }
}
