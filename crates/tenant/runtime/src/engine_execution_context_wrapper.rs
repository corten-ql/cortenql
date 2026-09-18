// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/EngineExecutionContextWrapper.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::input_like_base::InputLikeBase;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::internal_selection_set::internal_type;
use vd_tenant_api::root_object_field::RootObjectField;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object::EngineObject;
use vd_engine_api::resolve_selection_set_options::ResolveSelectionSetOptions;
use vd_engine_api::cached_document_parser::CachedDocumentParser;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_errors::exceptions::handle_framework_errors_suspend;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;
use crate::selection_set_impl::SelectionSetImpl;
use crate::grt_constructor_extensions::to_object_grt;

// Kotlin line 31
pub trait EngineExecutionContextWrapper {
    fn engine_execution_context(&self) -> EngineExecutionContext;
    async fn query<T>(&self, ctx: InternalContext, selections: SelectionSet<T>) -> T;
    async fn mutation<T>(&self, ctx: InternalContext, selections: SelectionSet<T>) -> T;
    fn node_ref<T>(&self, ctx: InternalContext, global_id: GlobalID<T>) -> T;
    fn selections_for_operation<T>(&self, type_: Type<T>, operation_text: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T>;
    fn root_field_ref<A, BR>(&self, ctx: InternalContext, field: RootObjectField<KotlinAny, BR, A>, arguments: A) -> BR;
}

// Kotlin line 69
pub struct EngineExecutionContextWrapperImpl {
    pub engine_execution_context: EngineExecutionContext,
    known_fragments: HashMap<String, FragmentDefinition>,
}

impl EngineExecutionContextWrapperImpl {
    pub fn new(engine_execution_context: EngineExecutionContext, known_fragments: HashMap<String, FragmentDefinition>) -> Self {
        Self { engine_execution_context, known_fragments }
    }

    pub async fn query<T>(&self, ctx: InternalContext, selections: SelectionSet<T>) -> T { todo!("translate CallExpression at Kotlin line 77") }

    pub async fn mutation<T>(&self, ctx: InternalContext, selections: SelectionSet<T>) -> T { todo!("translate CallExpression at Kotlin line 88") }

    fn get_engine_selection_set(&self) -> Inferred { todo!("translate SafeQualifiedExpression at Kotlin line 96").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 97")) }

    pub fn selections_for_operation<T>(&self, type_: Type<T>, operation_text: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T> { todo!("translate CallExpression at Kotlin line 108") }

    pub fn node_ref<T>(&self, ctx: InternalContext, global_id: GlobalID<T>) -> T { todo!("translate CallExpression at Kotlin line 130") }

    pub fn root_field_ref<A, T>(&self, ctx: InternalContext, field: RootObjectField<KotlinAny, T, A>, arguments: A) -> T { todo!("translate CallExpression at Kotlin line 145") }
}
