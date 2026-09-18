// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/VariablesResolvers.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::engine_value_conv::EngineValueConv;
use crate::config::Config;
use crate::random_source_ext::fork;
use crate::random_source_ext::maybe_delay;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::VariablesResolver;

// Kotlin line 22
pub trait VariablesResolverGen {
    fn gen_(&self, tfc: TypeOrFieldCoordinate, variable_definition: VariableDefinition, for_checker: bool, depth: i32) -> EngineVariablesResolver;
}

pub struct VariablesResolverGen_Companion {

}

impl VariablesResolverGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> VariablesResolverGen { todo!("translate CallExpression at Kotlin line 37") }
}

// Kotlin line 61
pub struct VariablesResolver {

}

impl VariablesResolver {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait VariablesResolver_Factory {
    fn create_variables_resolver(&self, params: Params) -> EngineVariablesResolver;
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesResolver_Factory_Params {
    pub tfc: TypeOrFieldCoordinate,
    pub def: VariableDefinition,
    pub required_selection_set: Option<RequiredSelectionSet>,
    pub exercise_required_selections: bool,
    pub schema: EngineSchema,
    pub cfg: Config,
    pub rs: RandomSource,
}

impl VariablesResolver_Factory_Params {
    pub fn new(tfc: TypeOrFieldCoordinate, def: VariableDefinition, required_selection_set: Option<RequiredSelectionSet>, exercise_required_selections: bool, schema: EngineSchema, cfg: Config, rs: RandomSource) -> Self {
        Self { tfc, def, required_selection_set, exercise_required_selections, schema, cfg, rs }
    }
}

pub struct VariablesResolver_Factory_Arbitrary {

}

impl VariablesResolver_Factory_Arbitrary {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_variables_resolver(&self, params: Params) -> EngineVariablesResolver { todo!("translate ObjectLiteralExpression at Kotlin line 82") }
}

pub struct VariablesResolver_Factory_Instrumented {
    pub underlying: Factory,
    pub resolvers: Inferred,
    pub recorder: Inferred,
    pub all_resolvers: Vec<Instrumented>,
}

impl VariablesResolver_Factory_Instrumented {
    pub fn new(underlying: Factory) -> Self {
        Self { underlying, resolvers: HashMap::new(), recorder: CallRecorder::todo!("translate CallExpression at Kotlin line 126"), all_resolvers: todo!("derive property at Kotlin line 134") }
    }

    pub fn resolver(&self, tfc: TypeOrFieldCoordinate, variable_name: String) -> Instrumented { require_not_null(self.resolvers[todo!("translate BinaryExpression at Kotlin line 140")]) }

    pub fn create_variables_resolver(&self, params: Params) -> EngineVariablesResolver { recorder(params) }
}

pub struct VariablesResolver_Instrumented {
    pub underlying: EngineVariablesResolver,
    pub recorder: Inferred,
}

impl VariablesResolver_Instrumented {
    pub fn new(underlying: EngineVariablesResolver) -> Self {
        Self { underlying, recorder: todo!("translate CallExpression at Kotlin line 154") }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { recorder(Args::new(ctx, context)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesResolver_Instrumented_Args {
    pub ctx: ResolveCtx,
    pub context: EngineExecutionContext,
}

impl VariablesResolver_Instrumented_Args {
    pub fn new(ctx: ResolveCtx, context: EngineExecutionContext) -> Self {
        Self { ctx, context }
    }
}
