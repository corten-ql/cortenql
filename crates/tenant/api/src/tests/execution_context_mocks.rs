// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/mocks/ExecutionContextMocks.kt
use std::collections::{HashMap, HashSet};
use crate::base_field_execution_context::Caller;
use crate::connection_field_execution_context::ConnectionFieldExecutionContext;
use crate::execution_context::ExecutionContext;
use crate::field_execution_context::FieldExecutionContext;
use crate::mutation_field_execution_context::MutationFieldExecutionContext;
use crate::resolver_execution_context::ResolverExecutionContext;
use crate::base_field_execution_context::ResolverOwnedSelectionsContext;
use crate::root_field_call::RootFieldCall;
use crate::base_field_execution_context::SelectiveFieldExecutionContext;
use crate::node_execution_context::SelectiveNodeExecutionContext;
use crate::mutation_from_annotation::MutationFromAnnotation;
use crate::query_from_annotation::QueryFromAnnotation;
use crate::global_id::GlobalID;
use crate::default_grt_conv_factory::DefaultGRTConvFactory;
use crate::grt_conv_factory::GRTConvFactory;
use crate::internal_context::InternalContext;
use crate::reflection_loader::ReflectionLoader;
use crate::selection_set_factory::SelectionSetFactory;
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::tests::reference_spy::ReferenceSpy;
use crate::arguments::Arguments;
use crate::composite_output::CompositeOutput;
use crate::connection::Connection;
use crate::connection_arguments::ConnectionArguments;
use crate::mutation::Mutation;
use crate::node_object::NodeCompositeOutput;
use crate::node_object::NodeObject;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::node_engine_object_data::NodeEngineObjectData;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::tests::mocks::MockSchema;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use vd_tenant_runtime::grt_constructor_extensions::to_object_grt;

// Kotlin line 49
pub trait PrebakedResults<T> {
    fn get(&self, selections: SelectionSet<T>) -> T;
}

// Kotlin line 53
pub fn operation_text_as_fragment_selections(operation_text: String, type_name: String) -> String {
    let document = SelectionsParserUtils::todo!("translate CallExpression at Kotlin line 68");
    return AstPrinter::print_ast(document);
}

// Kotlin line 74
fn selections_for_operation<T>(receiver: Option<SelectionSetFactory>, type_: Type<T>, operation_text: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T> {
    let factory = self.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 80"));
    return factory.selections_on(type_, operation_text_as_fragment_selections(operation_text, type_.name), variables);
}

// Kotlin line 84
pub struct EmptyPrebakedResults<T> {

}

impl<T> EmptyPrebakedResults<T> {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get(&self, selections: SelectionSet<T>) -> T {
        todo!("map exception to Result at Kotlin line 86");
    }
}

// Kotlin line 90
pub struct MockNodeEngineObjectData {
    pub id: String,
    pub type_: GraphQLObjectType,
}

impl MockNodeEngineObjectData {
    pub fn new(id: String, type_: GraphQLObjectType) -> Self {
        Self { id, type_ }
    }

    pub async fn fetch(&self, selection: String) -> KotlinAny { id_or_throw(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> KotlinAny { id_or_throw(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> {
        todo!("map exception to Result at Kotlin line 106");
    }

    fn id_or_throw(&self, selection: String) -> KotlinAny {
        if selection == "id".to_owned() {
            return self.id;
        };
        todo!("map exception to Result at Kotlin line 113");
    }
}

// Kotlin line 117
pub fn execution_context() -> ExecutionContext { todo!("property initialization at Kotlin line 117") }

// Kotlin line 128
pub fn resolver_execution_context() -> ResolverExecutionContext<Query> { todo!("property initialization at Kotlin line 128") }

// Kotlin line 140
pub struct MockInternalContext {
    pub schema: EngineSchema,
    pub global_id_codec: GlobalIDCodec,
    pub reflection_loader: ReflectionLoader,
    pub grt_conv_factory: GRTConvFactory,
}

impl MockInternalContext {
    pub fn new(schema: EngineSchema, global_id_codec: GlobalIDCodec, reflection_loader: ReflectionLoader, grt_conv_factory: GRTConvFactory) -> Self {
        Self { schema, global_id_codec, reflection_loader, grt_conv_factory }
    }

    pub fn deserialize_global_id<T>(&self, serialized: String) -> GlobalID<T> {
        todo!("translate DestructuringDeclaration at Kotlin line 155");
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 157");
        return GlobalID::new(type_, local_id);
    }
}

pub struct MockInternalContext_Companion {

}

impl MockInternalContext_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, schema: EngineSchema, grt_package: String, class_loader: ClassLoader) -> MockInternalContext { MockInternalContext::new(schema, GlobalIDCodecDefault, mock_reflection_loader(grt_package, class_loader)) }
}

// Kotlin line 170
pub struct MockExecutionContext {
    pub internal_context: InternalContext,
    pub request_context: Option<KotlinAny>,
}

impl MockExecutionContext {
    pub fn new(internal_context: InternalContext, request_context: Option<KotlinAny>) -> Self {
        Self { internal_context, request_context }
    }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T> {
        return GlobalID::new(type_, internal_id);
    }
}

pub struct MockExecutionContext_Companion {

}

impl MockExecutionContext_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, schema: EngineSchema, class_loader: ClassLoader) -> MockResolverExecutionContext<Query> { MockResolverExecutionContext::new(MockInternalContext::create(schema, class_loader)) }
}

// Kotlin line 197
pub struct MockResolverExecutionContext<Q> {
    internal_context: InternalContext,
    pub query_results: PrebakedResults<Query>,
    selection_set_factory: Option<SelectionSetFactory>,
    reference_spy: Option<ReferenceSpy>,
}

impl<Q> MockResolverExecutionContext<Q> {
    pub fn new(internal_context: InternalContext, query_results: PrebakedResults<Query>, selection_set_factory: Option<SelectionSetFactory>, reference_spy: Option<ReferenceSpy>) -> Self {
        Self { internal_context, query_results, selection_set_factory, reference_spy }
    }

    fn query<T>(&self, selections: SelectionSet<T>) -> T {
        todo!("translate AnnotatedExpression at Kotlin line 217");
    }

    pub async fn query(&self, operation: QueryFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> Q {
        let query_type_name = schema.schema.query_type.name;
        let selection_set = self.selection_set_factory.selections_for_operation(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 229"), operation.operation_text, variables);
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 233");
    }

    pub fn ref_<T>(&self, global_id: GlobalID<T>) -> T {
        let id = global_id_codec.serialize(global_id.type_.name, global_id.internal_id);
        let graphql_object_type = schema.schema.get_object_type(global_id.type_.name);
        return MockNodeEngineObjectData::new(id, graphql_object_type)::to_object_grt(self, global_id.type_.kcls);
    }

    pub fn ref_<T>(&self, call: RootFieldCall<T>) -> T {
        let field = call.field();
        let reference_spy = reference_spy.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 245"));
        return reference_spy.answer_reference(field, call.arguments(self), self.internal_context);
    }

    pub fn global_id_string_for<T>(&self, type_: Type<T>, internal_id: String) -> String {
        return global_id_codec.serialize(type_.name, internal_id);
    }
}

pub struct MockResolverExecutionContext_Companion {

}

impl MockResolverExecutionContext_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create(&self, schema: EngineSchema, class_loader: ClassLoader) -> MockResolverExecutionContext<Query> { MockResolverExecutionContext::new(MockInternalContext::create(schema, class_loader)) }
}

// Kotlin line 267
pub struct MockFieldExecutionContext<O, Q, A, R> {
    pub object_value: O,
    pub query_value: Q,
    pub arguments: A,
    pub request_context: Option<KotlinAny>,
    selections_value: SelectionSet<R>,
    pub internal_context: InternalContext,
    pub query_results: PrebakedResults<Query>,
    pub selection_set_factory: Option<SelectionSetFactory>,
    pub reference_spy: Option<ReferenceSpy>,
    owned_selections_value: SelectionSet<R>,
    pub caller: Option<Caller>,
}

impl<O, Q, A, R> MockFieldExecutionContext<O, Q, A, R> {
    pub fn new(object_value: O, query_value: Q, arguments: A, request_context: Option<KotlinAny>, selections_value: SelectionSet<R>, internal_context: InternalContext, query_results: PrebakedResults<Query>, selection_set_factory: Option<SelectionSetFactory>, reference_spy: Option<ReferenceSpy>, owned_selections_value: SelectionSet<R>, caller: Option<Caller>) -> Self {
        Self { object_value, query_value, arguments, request_context, selections_value, internal_context, query_results, selection_set_factory, reference_spy, owned_selections_value, caller }
    }

    pub fn selections(&self) -> Inferred { self.selections_value }

    pub fn owned_selections(&self) -> Inferred { self.owned_selections_value }

    pub async fn get_object_value(&self) -> O { self.object_value }

    pub async fn get_query_value(&self) -> Q { self.query_value }
}

// Kotlin line 303
pub struct MockConnectionFieldExecutionContext<O, Q, A, R> {
    pub object_value: O,
    pub query_value: Q,
    pub arguments: A,
    pub request_context: Option<KotlinAny>,
    selections_value: SelectionSet<R>,
    pub internal_context: InternalContext,
    pub query_results: PrebakedResults<Query>,
    pub selection_set_factory: Option<SelectionSetFactory>,
    pub reference_spy: Option<ReferenceSpy>,
    owned_selections_value: SelectionSet<R>,
    pub caller: Option<Caller>,
}

impl<O, Q, A, R> MockConnectionFieldExecutionContext<O, Q, A, R> {
    pub fn new(object_value: O, query_value: Q, arguments: A, request_context: Option<KotlinAny>, selections_value: SelectionSet<R>, internal_context: InternalContext, query_results: PrebakedResults<Query>, selection_set_factory: Option<SelectionSetFactory>, reference_spy: Option<ReferenceSpy>, owned_selections_value: SelectionSet<R>, caller: Option<Caller>) -> Self {
        Self { object_value, query_value, arguments, request_context, selections_value, internal_context, query_results, selection_set_factory, reference_spy, owned_selections_value, caller }
    }

    pub fn selections(&self) -> Inferred { self.selections_value }

    pub fn owned_selections(&self) -> Inferred { self.owned_selections_value }

    pub async fn get_object_value(&self) -> O { self.object_value }

    pub async fn get_query_value(&self) -> Q { self.query_value }
}

// Kotlin line 338
pub struct MockMutationFieldExecutionContext<Q, M, A, R> {
    pub arguments: A,
    pub request_context: Option<KotlinAny>,
    selections_value: SelectionSet<R>,
    pub internal_context: InternalContext,
    pub query_results: PrebakedResults<Query>,
    mutation_results: PrebakedResults<Mutation>,
    selection_set_factory: Option<SelectionSetFactory>,
    pub reference_spy: Option<ReferenceSpy>,
    owned_selections_value: SelectionSet<R>,
    pub caller: Option<Caller>,
}

impl<Q, M, A, R> MockMutationFieldExecutionContext<Q, M, A, R> {
    pub fn new(arguments: A, request_context: Option<KotlinAny>, selections_value: SelectionSet<R>, internal_context: InternalContext, query_results: PrebakedResults<Query>, mutation_results: PrebakedResults<Mutation>, selection_set_factory: Option<SelectionSetFactory>, reference_spy: Option<ReferenceSpy>, owned_selections_value: SelectionSet<R>, caller: Option<Caller>) -> Self {
        Self { arguments, request_context, selections_value, internal_context, query_results, mutation_results, selection_set_factory, reference_spy, owned_selections_value, caller }
    }

    pub fn selections(&self) -> Inferred { self.selections_value }

    pub fn owned_selections(&self) -> Inferred { self.owned_selections_value }

    fn mutation<T>(&self, selections: SelectionSet<T>) -> T {
        todo!("translate AnnotatedExpression at Kotlin line 367");
    }

    pub async fn mutation(&self, operation: MutationFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> M {
        let mutation_type_name = schema.schema.mutation_type.name;
        let mutation_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 378");
        return mutation(self.selection_set_factory.selections_for_operation(mutation_type, operation.operation_text, variables));
    }
}

// Kotlin line 389
pub struct MockNodeExecutionContext<R> {
    pub id: GlobalID<R>,
    pub request_context: Option<KotlinAny>,
    selections_value: SelectionSet<R>,
    pub internal_context: InternalContext,
    pub query_results: PrebakedResults<Query>,
    pub selection_set_factory: Option<SelectionSetFactory>,
    pub reference_spy: Option<ReferenceSpy>,
    owned_selections_value: SelectionSet<R>,
}

impl<R> MockNodeExecutionContext<R> {
    pub fn new(id: GlobalID<R>, request_context: Option<KotlinAny>, selections_value: SelectionSet<R>, internal_context: InternalContext, query_results: PrebakedResults<Query>, selection_set_factory: Option<SelectionSetFactory>, reference_spy: Option<ReferenceSpy>, owned_selections_value: SelectionSet<R>) -> Self {
        Self { id, request_context, selections_value, internal_context, query_results, selection_set_factory, reference_spy, owned_selections_value }
    }

    pub fn selections(&self) -> Inferred { self.selections_value }

    pub fn owned_selections(&self) -> Inferred { self.owned_selections_value }
}
