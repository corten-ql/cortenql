// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/mapping/GRTDomain.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::engine_selection_set_provider::EngineSelectionSetProvider;
use crate::input_like_base::InputLikeBase;
use crate::internal_context::InternalContext;
use crate::key_mapping::KeyMapping;
use crate::object_base::ObjectBase;
use crate::internal_context::internal;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use crate::grt::GRT;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::domain::Domain;
use vd_shared_mapping::ir::IR;

// Kotlin line 20
pub struct GRTDomain<T> {
    ctx: InternalContext,
    selection_set: Option<EngineSelectionSet>,
    key_mapping: KeyMapping,
    pub conv: Conv<T, Object>,
}

impl<T> GRTDomain<T> {
    pub fn new(ctx: InternalContext, selection_set: Option<EngineSelectionSet>, key_mapping: KeyMapping) -> Self {
        Self { ctx, selection_set, key_mapping, conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 29"), todo!("translate LambdaExpression at Kotlin line 48"), "GRTDomain".to_owned())::handle_framework_errors("Error in GRTDomain.conv".to_owned()) }
    }
}

pub struct GRTDomain_Companion {

}

impl GRTDomain_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn for_selection_set<T>(&self, ctx: ExecutionContext, selection_set: SelectionSet<T>, key_mapping: KeyMapping) -> Domain<T> { GRTDomain::new(ctx.internal, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 69")).engine_selection_set, key_mapping) }

    pub fn for_type<T>(&self, ctx: ExecutionContext) -> Domain<T> { GRTDomain::new(ctx.internal, None, KeyMapping::field_name_to_field_name) }

    pub fn invoke(&self, ctx: ExecutionContext) -> Domain<GRT> { GRTDomain::new(ctx.internal, None, KeyMapping::field_name_to_field_name) }
}
