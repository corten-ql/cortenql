// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/context/factory/ResolverExecutionContextFactory.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::connection_resolver_base::ConnectionResolverBase;
use vd_tenant_api::field_resolver_base::FieldResolverBase;
use vd_tenant_api::mutation_resolver_base::MutationResolverBase;
use vd_tenant_api::resolver_base::ResolverBase;
use vd_tenant_api::base_field_execution_context::BaseFieldExecutionContext;
use vd_tenant_api::connection_field_execution_context::ConnectionFieldExecutionContext;
use vd_tenant_api::field_execution_context::FieldExecutionContext;
use vd_tenant_api::mutation_field_execution_context::MutationFieldExecutionContext;
use vd_tenant_api::node_execution_context::NodeExecutionContext;
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::grt_conv_factory::GRTConvFactory;
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_tenant_api::connection::Connection;
use vd_tenant_api::connection_arguments::ConnectionArguments;
use vd_tenant_api::mutation::Mutation;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_tenant_api::query::Query;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverType;
use crate::connection_field_execution_context_impl::ConnectionFieldExecutionContextImpl;
use crate::engine_execution_context_wrapper::EngineExecutionContextWrapperImpl;
use crate::field_execution_context_impl::FieldExecutionContextImpl;
use crate::mutation_field_execution_context_impl::MutationFieldExecutionContextImpl;
use crate::node_execution_context_impl::NodeExecutionContextImpl;
use crate::variables_provider_context_impl::VariablesProviderContextImpl;
use crate::internal_context_impl::InternalContextImpl;
use crate::selection_set_impl::SelectionSetImpl;
use crate::grt_constructor_extensions::to_input_like_grt;

// Kotlin line 45
pub struct ResolverExecutionContextFactoryBase<R> {
    pub result_type: Type<CompositeOutput>,
    to_non_composite_selection_set: ResolverExecutionContextFactoryBase<Inferred>,
    to_composite_selection_set: ResolverExecutionContextFactoryBase<Inferred>,
    pub to_selection_set: ResolverExecutionContextFactoryBase<Inferred>,
}

impl<R> ResolverExecutionContextFactoryBase<R> {
    pub fn new(result_type: Type<CompositeOutput>) -> Self {
        Self { result_type, to_non_composite_selection_set: todo!("translate LambdaExpression at Kotlin line 48"), to_composite_selection_set: todo!("translate LambdaExpression at Kotlin line 56"), to_selection_set: if result_type.kcls == todo!("translate ClassLiteralExpression at Kotlin line 65") {
        self.to_non_composite_selection_set;
    } else {
        self.to_composite_selection_set;
    } }
    }

    pub fn owned_selection_set(&self, engine_execution_context: EngineExecutionContext, selections: Option<EngineSelectionSet>, resolver_type: ResolverType) -> Lazy<SelectionSet<R>> { todo!("translate CallExpression at Kotlin line 76") }
}

// Kotlin line 88
pub struct NodeExecutionContextFactory {
    reflection_loader: ReflectionLoader,
    pub result_type: Type<NodeObject>,
    grt_conv_factory: GRTConvFactory,
    known_fragments: HashMap<String, FragmentDefinition>,
}

impl NodeExecutionContextFactory {
    pub fn new(reflection_loader: ReflectionLoader, result_type: Type<NodeObject>, grt_conv_factory: GRTConvFactory, known_fragments: HashMap<String, FragmentDefinition>) -> Self {
        Self { reflection_loader, result_type, grt_conv_factory, known_fragments }
    }

    pub fn invoke(&self, engine_execution_context: EngineExecutionContext, selections: Option<EngineSelectionSet>, request_context: Option<KotlinAny>, id: String) -> NodeExecutionContext<KotlinAny> {
        let internal_context = InternalContextImpl::new(engine_execution_context.full_schema, engine_execution_context.global_id_codec, self.reflection_loader, self.grt_conv_factory);
        return NodeExecutionContextImpl::new(internal_context, EngineExecutionContextWrapperImpl::new(engine_execution_context, self.known_fragments), self.to_selection_set(selections), request_context, internal_context.deserialize_global_id(id), owned_selection_set(engine_execution_context, selections, ResolverType::node));
    }
}

// Kotlin line 112
pub trait VariablesProviderContextFactory {
    fn create_variables_provider_context(&self, engine_execution_context: EngineExecutionContext, request_context: Option<KotlinAny>, raw_arguments: HashMap<String, Option<KotlinAny>>) -> VariablesProviderContext<Arguments>;
}

// Kotlin line 120
pub struct FieldExecutionContextFactory {
    expected_context_interface: Class<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>,
    reflection_loader: ReflectionLoader,
    pub result_type: Type<CompositeOutput>,
    arguments_cls: KClass<Arguments>,
    object_cls: KClass<Object>,
    query_cls: KClass<Query>,
    grt_conv_factory: GRTConvFactory,
    graphql_type_name: Option<String>,
    graphql_field_name: Option<String>,
    known_fragments: HashMap<String, FragmentDefinition>,
}

impl FieldExecutionContextFactory {
    pub fn new(expected_context_interface: Class<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>>, reflection_loader: ReflectionLoader, result_type: Type<CompositeOutput>, arguments_cls: KClass<Arguments>, object_cls: KClass<Object>, query_cls: KClass<Query>, grt_conv_factory: GRTConvFactory, graphql_type_name: Option<String>, graphql_field_name: Option<String>, known_fragments: HashMap<String, FragmentDefinition>) -> Self {
        Self { expected_context_interface, reflection_loader, result_type, arguments_cls, object_cls, query_cls, grt_conv_factory, graphql_type_name, graphql_field_name, known_fragments }
    }

    pub fn invoke(&self, engine_execution_context: EngineExecutionContext, engine_selections: Option<EngineSelectionSet>, request_context: Option<KotlinAny>, raw_arguments: HashMap<String, Option<KotlinAny>>, sync_object_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>, sync_query_value_getter: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny> {
        let internal_context = InternalContextImpl::new(engine_execution_context.full_schema, engine_execution_context.global_id_codec, self.reflection_loader, self.grt_conv_factory);
        let engine_execution_context_wrapper = EngineExecutionContextWrapperImpl::new(engine_execution_context, self.known_fragments);
        let owned_selections = owned_selection_set(engine_execution_context, engine_selections, ResolverType::field);
        return todo!("translate WhenExpression at Kotlin line 152");
    }

    pub fn create_variables_provider_context(&self, engine_execution_context: EngineExecutionContext, request_context: Option<KotlinAny>, raw_arguments: HashMap<String, Option<KotlinAny>>) -> VariablesProviderContext<Arguments> {
        let ic = InternalContextImpl::new(engine_execution_context.full_schema, engine_execution_context.global_id_codec, self.reflection_loader, self.grt_conv_factory);
        return VariablesProviderContextImpl::new(ic, request_context, raw_arguments.to_input_like_grt(ic, self.arguments_cls, self.graphql_type_name, self.graphql_field_name));
    }
}

pub struct FieldExecutionContextFactory_Companion {

}

impl FieldExecutionContextFactory_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of(&self, resolver_class: Class<ResolverBase<KotlinAny>>, reflection_loader: ReflectionLoader, type_name: String, field_name: String, has_arguments: bool, query_type_name: String, return_type_name: Option<String>, grt_conv_factory: GRTConvFactory, known_fragments: HashMap<String, FragmentDefinition>) -> FieldExecutionContextFactory {
        let expected_context_interface = resolve_expected_context_interface(resolver_class);
        let query_cls = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 217");
        let object_cls = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 218");
        let arguments_cls = resolve_arguments_cls(reflection_loader, type_name, field_name, has_arguments);
        let return_type_k_class = todo!("translate SafeQualifiedExpression at Kotlin line 222");
        let result_type = Type::of_class(return_type_k_class.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 229")));
        return FieldExecutionContextFactory::new(expected_context_interface, reflection_loader, result_type, arguments_cls, object_cls, query_cls, grt_conv_factory, type_name, field_name, known_fragments);
    }

    pub fn of(&self, resolver_class: Class<ResolverBase<KotlinAny>>, reflection_loader: ReflectionLoader, schema: EngineSchema, type_name: String, field_name: String, grt_conv_factory: GRTConvFactory, known_fragments: HashMap<String, FragmentDefinition>) -> FieldExecutionContextFactory {
        let field_def = todo!("translate SafeQualifiedExpression at Kotlin line 263").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 264"));
        let expected_context_interface = resolve_expected_context_interface(resolver_class);
        let query_cls = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 267");
        let object_cls = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 268");
        let arguments_cls = resolve_arguments_cls(reflection_loader, type_name, field_name, field_def.arguments.is_not_empty());
        let result_type = Type::of_class(todo!("translate SafeQualifiedExpression at Kotlin line 272").unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 274")));
        return FieldExecutionContextFactory::new(expected_context_interface, reflection_loader, result_type, arguments_cls, object_cls, query_cls, grt_conv_factory, type_name, field_name, known_fragments);
    }

    fn resolve_expected_context_interface(&self, resolver_class: Class<ResolverBase<KotlinAny>>) -> Class<BaseFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny>> {
        return todo!("translate WhenExpression at Kotlin line 293");
    }

    fn resolve_arguments_cls(&self, reflection_loader: ReflectionLoader, type_name: String, field_name: String, has_arguments: bool) -> KClass<Arguments> { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 316") }
}
