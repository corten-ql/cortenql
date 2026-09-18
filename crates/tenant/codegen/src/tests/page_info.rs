// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/PageInfo.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 12
pub struct PageInfo {
    pub context: InternalContext,
    pub engine_object: EngineObject,
}

impl PageInfo {
    pub fn new(context: InternalContext, engine_object: EngineObject) -> Self {
        Self { context, engine_object }
    }

    pub fn get_has_next_page_or_throw(&self, alias: Option<String>) -> Boolean { TODO::new() }

    pub fn get_has_next_page_or_throw(&self) -> Boolean { TODO::new() }

    pub fn get_has_next_page(&self, alias: Option<String>) -> Option<Boolean> { TODO::new() }

    pub fn get_has_next_page(&self) -> Option<Boolean> { TODO::new() }

    pub fn get_has_previous_page_or_throw(&self, alias: Option<String>) -> Boolean { TODO::new() }

    pub fn get_has_previous_page_or_throw(&self) -> Boolean { TODO::new() }

    pub fn get_has_previous_page(&self, alias: Option<String>) -> Option<Boolean> { TODO::new() }

    pub fn get_has_previous_page(&self) -> Option<Boolean> { TODO::new() }

    pub fn get_start_cursor_or_throw(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_start_cursor_or_throw(&self) -> Option<String> { TODO::new() }

    pub fn get_start_cursor(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_start_cursor(&self) -> Option<String> { TODO::new() }

    pub fn get_end_cursor_or_throw(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_end_cursor_or_throw(&self) -> Option<String> { TODO::new() }

    pub fn get_end_cursor(&self, alias: Option<String>) -> Option<String> { TODO::new() }

    pub fn get_end_cursor(&self) -> Option<String> { TODO::new() }

    pub fn to_builder(&self) -> Builder { Builder::new(context, engine_object.type_, to_builder_eod()) }
}

pub struct PageInfo_of {

}

impl PageInfo_of {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, context: ExecutionContext, block: Inferred) -> PageInfo { Builder::new(context)::apply(block)::build() }
}

pub struct PageInfo_Builder {

}

impl PageInfo_Builder {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn has_next_page(&self, value: Boolean) -> Builder { TODO::new() }

    pub fn has_previous_page(&self, value: Boolean) -> Builder { TODO::new() }

    pub fn start_cursor(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn end_cursor(&self, value: Option<String>) -> Builder { TODO::new() }

    pub fn put(&self, name: String, value: Option<KotlinAny>) -> Builder { TODO::new() }

    pub fn build(&self) -> PageInfo { TODO::new() }
}

pub struct PageInfo_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl PageInfo_Reflection {
    pub fn new() -> Self {
        Self { name: "PageInfo".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 76") }
    }
}

pub struct PageInfo_Fields {
    pub typename: Field<PageInfo>,
    pub has_next_page: Field<PageInfo>,
    pub has_previous_page: Field<PageInfo>,
    pub start_cursor: Field<PageInfo>,
    pub end_cursor: Field<PageInfo>,
}

impl PageInfo_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.page_info.reflection), has_next_page: viaduct.api.internal.FieldImpl::new("hasNextPage".to_owned(), viaduct.api.grts.page_info.reflection), has_previous_page: viaduct.api.internal.FieldImpl::new("hasPreviousPage".to_owned(), viaduct.api.grts.page_info.reflection), start_cursor: viaduct.api.internal.FieldImpl::new("startCursor".to_owned(), viaduct.api.grts.page_info.reflection), end_cursor: viaduct.api.internal.FieldImpl::new("endCursor".to_owned(), viaduct.api.grts.page_info.reflection) }
    }
}
