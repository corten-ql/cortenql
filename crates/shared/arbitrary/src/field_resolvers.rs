// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/FieldResolvers.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::maybe_delay;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::coordinate::gj;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;

// Kotlin line 24
pub fn field_resolver_executor(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<FieldResolverExecutor> { todo!("translate CallExpression at Kotlin line 43") }

// Kotlin line 49
pub fn field_resolver_executor(receiver: Companion, schema: EngineSchema, coord: Coordinate, cfg: Config) -> Arb<FieldResolverExecutor> {
    assert!(todo!("translate IsExpression at Kotlin line 59"));
    assert!(!coord.second.starts_with("__".to_owned()));
    require_not_null(schema.schema.get_field_definition(coord.gj));
    return todo!("translate CallExpression at Kotlin line 63");
}

// Kotlin line 76
pub trait FieldResolverExecutorGen {
    fn gen_(&self, coord: Coordinate) -> FieldResolverExecutor;
}

pub struct FieldResolverExecutorGen_Companion {

}

impl FieldResolverExecutorGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> FieldResolverExecutorGen { todo!("translate CallExpression at Kotlin line 81") }
}

// Kotlin line 119
pub struct FieldResolverExecutorImpl {
    pub coord: Coordinate,
    pub is_selective: bool,
    pub is_batching: bool,
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    field_resolver: FieldResolver,
    pub resolver_id: String,
    pub metadata: ResolverMetadata,
    pub variables_from_function_provider: Option<VariableFromFunctionDefinitions>,
}

impl FieldResolverExecutorImpl {
    pub fn new(coord: Coordinate, is_selective: bool, is_batching: bool, object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, field_resolver: FieldResolver) -> Self {
        Self { coord, is_selective, is_batching, object_selection_set, query_selection_set, field_resolver, resolver_id: todo!("translate StringTemplateExpression at Kotlin line 127"), metadata: ResolverMetadata::for_modern(self.resolver_id), variables_from_function_provider: todo!("translate SafeQualifiedExpression at Kotlin line 132") }
    }

    pub async fn batch_resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<Option<KotlinAny>>> { selectors.todo!("translate CallExpression at Kotlin line 157") }
}

// Kotlin line 164
pub trait FieldResolver {
    async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> Option<KotlinAny>;
}

pub struct FieldResolver_Instrumented {
    underlying: FieldResolver,
    pub recorder: Inferred,
}

impl FieldResolver_Instrumented {
    pub fn new(underlying: FieldResolver) -> Self {
        Self { underlying, recorder: todo!("translate CallExpression at Kotlin line 181") }
    }

    pub async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> Option<KotlinAny> { recorder(Args::new(selector, ctx)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_Instrumented_Args {
    pub selector: Selector,
    pub ctx: EngineExecutionContext,
}

impl FieldResolver_Instrumented_Args {
    pub fn new(selector: Selector, ctx: EngineExecutionContext) -> Self {
        Self { selector, ctx }
    }
}

pub trait FieldResolver_Factory {
    fn create_field_resolver(&self, params: Params) -> FieldResolver;
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldResolver_Factory_Params {
    pub schema: EngineSchema,
    pub field_resolver_value_gen: FieldResolverValueGen,
    pub resolver_config: ResolverConfig,
    pub coordinate_index: CoordinateIndex,
    pub selective: bool,
    pub exercise_required_selections: bool,
    pub coordinate: Coordinate,
    pub object_selection_set: Option<RequiredSelectionSet>,
    pub query_selection_set: Option<RequiredSelectionSet>,
    pub cfg: Config,
    pub rs: RandomSource,
}

impl FieldResolver_Factory_Params {
    pub fn new(schema: EngineSchema, field_resolver_value_gen: FieldResolverValueGen, resolver_config: ResolverConfig, coordinate_index: CoordinateIndex, selective: bool, exercise_required_selections: bool, coordinate: Coordinate, object_selection_set: Option<RequiredSelectionSet>, query_selection_set: Option<RequiredSelectionSet>, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, field_resolver_value_gen, resolver_config, coordinate_index, selective, exercise_required_selections, coordinate, object_selection_set, query_selection_set, cfg, rs }
    }
}

pub struct FieldResolver_Factory_Arbitrary {

}

impl FieldResolver_Factory_Arbitrary {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_field_resolver(&self, params: Params) -> FieldResolver { Resolver::new(params) }
}

pub struct FieldResolver_Factory_Arbitrary_Resolver {
    pub params: Params,
    local_seed: Inferred,
}

impl FieldResolver_Factory_Arbitrary_Resolver {
    pub fn new(params: Params) -> Self {
        Self { params, local_seed: params.rs.random.next_long() }
    }

    pub async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> Option<KotlinAny> {
        let local_random = if self.params.rs.sample_weight(self.params.cfg[DeterministicResolveWeight]) {
            RandomSource::seeded(self.local_seed);
        } else {
            self.params.rs;
        };
        if self.params.exercise_required_selections {
            todo!("translate SafeQualifiedExpression at Kotlin line 240");
            todo!("translate SafeQualifiedExpression at Kotlin line 243");
        };
        local_random.maybe_delay(self.params.cfg[ResolverLatencyMillis]);
        maybe_throw_resolver_exception(self.params.cfg, FieldResolverExceptionWeight, local_random);
        let gen_ = ResolverValueGen::new(self.params.schema, self.params.resolver_config, self.params.cfg, self.params.coordinate_index, local_random);
        let result = gen_.gen_(self.params.coordinate, self.params.selective, selector.selections, EngineCtx::new(ctx));
        return result;
    }
}

pub struct FieldResolver_Factory_Instrumented {
    underlying: Factory,
    pub resolvers: Inferred,
    pub recorder: Inferred,
}

impl FieldResolver_Factory_Instrumented {
    pub fn new(underlying: Factory) -> Self {
        Self { underlying, resolvers: HashMap::new(), recorder: CallRecorder::todo!("translate CallExpression at Kotlin line 277") }
    }

    pub fn resolver(&self, coord: Coordinate) -> Instrumented { require_not_null(self.resolvers[coord]) }

    pub fn create_field_resolver(&self, params: Params) -> FieldResolver { recorder(params) }
}
