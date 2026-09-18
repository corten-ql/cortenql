// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/Checkers.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::count;
use crate::random_source_ext::fork;
use crate::random_source_ext::maybe_delay;
use crate::random_source_ext::sample_weight;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::checker_executor::CheckerExecutor;

// Kotlin line 24
pub fn checker_executor(receiver: Companion, schema: EngineSchema, tfc: TypeOrFieldCoordinate, cfg: Config) -> Arb<EngineCheckerExecutor> { todo!("translate CallExpression at Kotlin line 45") }

// Kotlin line 50
pub trait CheckerExecutorGen {
    fn gen_(&self, key: TypeOrFieldCoordinate) -> EngineCheckerExecutor;
}

pub struct CheckerExecutorGen_Companion {

}

impl CheckerExecutorGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> CheckerExecutorGen { CheckerExecutorGenImpl::new(env) }
}

// Kotlin line 58
pub struct CheckerExecutorGenImpl {
    env: ViaductGenEnv,
}

impl CheckerExecutorGenImpl {
    pub fn new(env: ViaductGenEnv) -> Self {
        Self { env }
    }

    pub fn gen_(&self, key: TypeOrFieldCoordinate) -> EngineCheckerExecutor {
        let factory = self.env.cfg[CheckerExecutorFactory];
        let required_selection_sets = todo!("translate CallExpression at Kotlin line 63").filter_not_null().todo!("translate CallExpression at Kotlin line 69").to_map();
        return factory.create_checker_executor(CheckerExecutor::Params::new(key, required_selection_sets, self.env.rs.sample_weight(self.env.cfg[ExerciseRequiredSelectionsWeight]), self.env.cfg, self.env.rs.fork()));
    }
}

// Kotlin line 84
pub struct CheckerExecutor {

}

impl CheckerExecutor {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerExecutor_Params {
    pub key: TypeOrFieldCoordinate,
    pub required_selection_sets: HashMap<String, RequiredSelectionSet>,
    pub exercise_required_selections: bool,
    pub cfg: Config,
    pub rs: RandomSource,
}

impl CheckerExecutor_Params {
    pub fn new(key: TypeOrFieldCoordinate, required_selection_sets: HashMap<String, RequiredSelectionSet>, exercise_required_selections: bool, cfg: Config, rs: RandomSource) -> Self {
        Self { key, required_selection_sets, exercise_required_selections, cfg, rs }
    }
}

pub trait CheckerExecutor_Factory {
    fn create_checker_executor(&self, params: Params) -> EngineCheckerExecutor;
}

pub struct CheckerExecutor_Factory_Arbitrary {

}

impl CheckerExecutor_Factory_Arbitrary {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn create_checker_executor(&self, params: Params) -> EngineCheckerExecutor { Impl::new(params) }
}

pub struct CheckerExecutor_Factory_Arbitrary_Impl {
    params: Params,
    pub required_selection_sets: Inferred,
    local_seed: Inferred,
}

impl CheckerExecutor_Factory_Arbitrary_Impl {
    pub fn new(params: Params) -> Self {
        Self { params, required_selection_sets: params.required_selection_sets, local_seed: params.rs.random.next_long() }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult {
        let local_random = if self.params.rs.sample_weight(self.params.cfg[DeterministicResolveWeight]) {
            RandomSource::seeded(self.local_seed);
        } else {
            self.params.rs;
        };
        if self.params.exercise_required_selections {
            todo!("translate ForExpression at Kotlin line 123");
        };
        maybe_throw_resolver_exception(self.params.cfg, CheckerExceptionWeight, local_random);
        local_random.maybe_delay(self.params.cfg[ResolverLatencyMillis]);
        return if local_random.sample_weight(self.params.cfg[CheckerErrorWeight]) {
            mk_error(local_random);
        } else {
            CheckerResult::success;
        };
    }

    fn mk_error(&self, rs: RandomSource) -> ErrorImpl { ErrorImpl::new(Arb::boolean()::next(rs)) }
}

pub struct CheckerExecutor_Factory_Arbitrary_ErrorImpl {
    pub is_error_for_resolver: bool,
    pub error: KotlinError,
}

impl CheckerExecutor_Factory_Arbitrary_ErrorImpl {
    pub fn new(is_error_for_resolver: bool) -> Self {
        Self { is_error_for_resolver, error: RuntimeException::new("Synthetic Checker error, configured by CheckerErrorWeight".to_owned()) }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool { self.is_error_for_resolver }

    pub fn combine(&self, field_result: Error) -> Error { self }
}

pub struct CheckerExecutor_Factory_Instrumented {
    pub underlying: Factory,
    pub checkers: Inferred,
    pub recorder: Inferred,
}

impl CheckerExecutor_Factory_Instrumented {
    pub fn new(underlying: Factory) -> Self {
        Self { underlying, checkers: HashMap::new(), recorder: CallRecorder::todo!("translate CallExpression at Kotlin line 154") }
    }

    pub fn type_checker(&self, type_name: String) -> Instrumented { require_not_null(self.checkers[todo!("translate BinaryExpression at Kotlin line 160")]) }

    pub fn field_checker(&self, coord: Coordinate) -> Instrumented { require_not_null(self.checkers[coord]) }

    pub fn create_checker_executor(&self, params: Params) -> EngineCheckerExecutor { recorder(params) }
}

pub struct CheckerExecutor_Instrumented {
    pub underlying: EngineCheckerExecutor,
    pub required_selection_sets: Inferred,
    pub recorder: Inferred,
}

impl CheckerExecutor_Instrumented {
    pub fn new(underlying: EngineCheckerExecutor) -> Self {
        Self { underlying, required_selection_sets: todo!("derive property at Kotlin line 173"), recorder: todo!("translate CallExpression at Kotlin line 182") }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult { recorder(Args::new(arguments, object_data_map, context, checker_type)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerExecutor_Instrumented_Args {
    pub arguments: HashMap<String, Option<KotlinAny>>,
    pub object_data_map: HashMap<String, Sync>,
    pub context: EngineExecutionContext,
    pub checker_type: CheckerType,
}

impl CheckerExecutor_Instrumented_Args {
    pub fn new(arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> Self {
        Self { arguments, object_data_map, context, checker_type }
    }
}
