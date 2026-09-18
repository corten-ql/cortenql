// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/mapping/JsonDomain.kt
use std::collections::{HashMap, HashSet};
use crate::execution_context::ExecutionContext;
use crate::engine_selection_set_provider::EngineSelectionSetProvider;
use crate::internal_context::InternalContext;
use crate::json_conv::JsonConv;
use crate::internal_context::internal;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use crate::input::Input;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::ensure_not_null;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::domain::Domain;
use vd_shared_mapping::ir::IR;

// Kotlin line 28
pub struct JsonDomain {

}

impl JsonDomain {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn for_type<T>(&self, ctx: ExecutionContext, type_: Type<T>) -> Domain<String> { Impl::new(ctx.internal, None, ResolveTypeName::Const::new(type_)) }

    pub fn for_type<T>(&self, ctx: ExecutionContext, type_: Type<T>) -> Domain<String> { Impl::new(ctx.internal, None, ResolveTypeName::Const::new(type_)) }

    pub fn for_selection_set<T>(&self, ctx: ExecutionContext, selection_set: SelectionSet<T>) -> Domain<String> {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 137");
        let type_ = selection_set.engine_selection_set.type_;
        return Impl::new(ctx.internal, selection_set.engine_selection_set, ResolveTypeName::Const::new(type_));
    }

    pub fn invoke(&self, ctx: ExecutionContext) -> Domain<String> { Impl::new(ctx.internal, None, ResolveTypeName::parse) }
}

pub struct JsonDomain_Impl {
    pub internal: InternalContext,
    pub selection_set: Option<EngineSelectionSet>,
    pub resolve_type_name: ResolveTypeName,
    pub conv: Conv<String, Object>,
}

impl JsonDomain_Impl {
    pub fn new(internal: InternalContext, selection_set: Option<EngineSelectionSet>, resolve_type_name: ResolveTypeName) -> Self {
        Self { internal, selection_set, resolve_type_name, conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 40"), todo!("translate LambdaExpression at Kotlin line 46"))::handle_framework_errors("Error in JsonDomain.conv".to_owned()) }
    }

    fn objectish_type(&self, name: String) -> GraphQLType {
        let type_ = todo!("translate CallExpression at Kotlin line 54");
        if todo!("translate IsExpression at Kotlin line 57") && todo!("translate IsExpression at Kotlin line 57") {
            todo!("map exception to Result at Kotlin line 58");
        };
        return type_;
    }
}

pub trait JsonDomain_ResolveTypeName {
    fn invoke(&self, json_string: String) -> String;
}

pub struct JsonDomain_ResolveTypeName_Const {
    pub type_name: String,
}

impl JsonDomain_ResolveTypeName_Const {
    pub fn new(type_name: String) -> Self {
        Self { type_name }
    }

    pub fn invoke(&self, json_string: String) -> String { self.type_name }
}

pub struct JsonDomain_ResolveTypeName_Parse {
    pub mapper: Inferred,
}

impl JsonDomain_ResolveTypeName_Parse {
    pub fn new() -> Self {
        Self { mapper: ObjectMapper::new() }
    }

    pub fn invoke(&self, json_string: String) -> String {
        let tree = self.mapper.read_tree(json_string);
        let type_name_node = tree["__typename".to_owned()].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 82"));
        return type_name_node.as_text();
    }
}
