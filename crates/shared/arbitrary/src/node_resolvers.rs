// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/NodeResolvers.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::maybe_delay;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::resolver_metadata::ResolverMetadata;
use vd_engine_api::resolver_instrumentation_context::ResolverInstrumentationContext;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;

// Kotlin line 18
pub fn node_resolver_executor(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<NodeResolverExecutor> { todo!("translate CallExpression at Kotlin line 30") }

// Kotlin line 36
pub fn node_resolver_executor(receiver: Companion, schema: EngineSchema, type_name: String, cfg: Config) -> Arb<NodeResolverExecutor> {
    assert!(todo!("translate BinaryExpression at Kotlin line 46"));
    return todo!("translate CallExpression at Kotlin line 48");
}

// Kotlin line 61
pub trait NodeResolverExecutorGen {
    fn gen_(&self, type_name: String) -> NodeResolverExecutor;
}

pub struct NodeResolverExecutorGen_Companion {

}

impl NodeResolverExecutorGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> NodeResolverExecutorGen { todo!("translate CallExpression at Kotlin line 66") }
}

// Kotlin line 95
pub struct NodeResolverExecutorImpl {
    pub type_name: String,
    pub is_selective: bool,
    pub is_batching: bool,
    node_resolver: NodeResolver,
    pub metadata: Inferred,
}

impl NodeResolverExecutorImpl {
    pub fn new(type_name: String, is_selective: bool, is_batching: bool, node_resolver: NodeResolver) -> Self {
        Self { type_name, is_selective, is_batching, node_resolver, metadata: ResolverMetadata::for_modern(type_name) }
    }

    pub async fn resolve(&self, selectors: Vec<Selector>, context: EngineExecutionContext, instrumentation_context: Option<ResolverInstrumentationContext>) -> HashMap<Selector, Result<EngineObjectData>> { selectors.todo!("translate CallExpression at Kotlin line 108") }
}

// Kotlin line 115
pub trait NodeResolver {
    async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> EngineObjectData;
}

pub struct NodeResolver_Instrumented {
    pub underlying: NodeResolver,
    pub recorder: Inferred,
}

impl NodeResolver_Instrumented {
    pub fn new(underlying: NodeResolver) -> Self {
        Self { underlying, recorder: todo!("translate CallExpression at Kotlin line 132") }
    }

    pub async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> EngineObjectData { recorder(Args::new(selector, ctx)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolver_Instrumented_Args {
    pub selector: Selector,
    pub ctx: EngineExecutionContext,
}

impl NodeResolver_Instrumented_Args {
    pub fn new(selector: Selector, ctx: EngineExecutionContext) -> Self {
        Self { selector, ctx }
    }
}

pub trait NodeResolver_Factory {
    fn create_node_resolver(&self, params: Params) -> NodeResolver;
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResolver_Factory_Params {
    pub schema: EngineSchema,
    pub node_resolver_value_gen: NodeResolverValueGen,
    pub resolver_config: ResolverConfig,
    pub coordinate_index: CoordinateIndex,
    pub type_name: String,
    pub selective: bool,
    pub cfg: Config,
    pub random: RandomSource,
}

impl NodeResolver_Factory_Params {
    pub fn new(schema: EngineSchema, node_resolver_value_gen: NodeResolverValueGen, resolver_config: ResolverConfig, coordinate_index: CoordinateIndex, type_name: String, selective: bool, cfg: Config, random: RandomSource) -> Self {
        Self { schema, node_resolver_value_gen, resolver_config, coordinate_index, type_name, selective, cfg, random }
    }
}

pub struct NodeResolver_Factory_Arbitrary {

}

impl NodeResolver_Factory_Arbitrary {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_node_resolver(&self, params: Params) -> NodeResolver { Resolver::new(params) }
}

pub struct NodeResolver_Factory_Arbitrary_Resolver {
    pub params: Params,
    local_seed: Inferred,
}

impl NodeResolver_Factory_Arbitrary_Resolver {
    pub fn new(params: Params) -> Self {
        Self { params, local_seed: params.random.random.next_long() }
    }

    pub async fn invoke(&self, selector: Selector, ctx: EngineExecutionContext) -> EngineObjectData {
        let local_random = if self.params.random.sample_weight(self.params.cfg[DeterministicResolveWeight]) {
            RandomSource::seeded(self.local_seed);
        } else {
            self.params.random;
        };
        local_random.maybe_delay(self.params.cfg[ResolverLatencyMillis]);
        maybe_throw_resolver_exception(self.params.cfg, NodeResolverExceptionWeight, local_random);
        return ResolverValueGen::new(self.params.schema, self.params.resolver_config, self.params.cfg, self.params.coordinate_index, local_random)::gen_(self.params.type_name, self.params.selective, selector.selections, EngineCtx::new(ctx));
    }
}

pub struct NodeResolver_Factory_Instrumented {
    pub underlying: Factory,
    pub resolvers: Inferred,
    pub recorder: Inferred,
}

impl NodeResolver_Factory_Instrumented {
    pub fn new(underlying: Factory) -> Self {
        Self { underlying, resolvers: HashMap::new(), recorder: CallRecorder::todo!("translate CallExpression at Kotlin line 194") }
    }

    pub fn resolver(&self, type_name: String) -> Instrumented { require_not_null(self.resolvers[type_name]) }

    pub fn create_node_resolver(&self, params: Params) -> Instrumented { recorder(params) }
}
