// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/Viaducts.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::config::Config;
use crate::random_source_ext::fork;
use crate::random_source_ext::sample_weight;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 26
pub fn viaduct(receiver: Companion, schema: EngineSchema, cfg: Option<Config>, engine2_enabled: bool) -> Arb<Viaduct> {
    let config = cfg.unwrap_or_else(|| if engine2_enabled {
        Config::default + (todo!("translate BinaryExpression at Kotlin line 68")) + (todo!("translate BinaryExpression at Kotlin line 69"));
    } else {
        Config::default;
    });
    let required_selections = config[RequiredSelectionSetWeight];
    todo!("translate CallExpression at Kotlin line 74");
    return todo!("translate CallExpression at Kotlin line 78");
}

// Kotlin line 84
pub trait ViaductGenEnv {
    fn schemas(&self) -> Schemas;
    fn resolver_config(&self) -> ResolverConfig;
    fn cfg(&self) -> Config;
    fn rs(&self) -> RandomSource;
    fn required_selection_set_gen(&self) -> RequiredSelectionSetGen;
    fn field_resolver_value_gen(&self) -> FieldResolverValueGen;
    fn node_resolver_value_gen(&self) -> NodeResolverValueGen;
    fn field_resolver_executor_gen(&self) -> FieldResolverExecutorGen;
    fn node_resolver_executor_gen(&self) -> NodeResolverExecutorGen;
    fn variables_resolver_gen(&self) -> VariablesResolverGen;
    fn checker_executor_gen(&self) -> CheckerExecutorGen;
    fn coordinate_index(&self) -> CoordinateIndex;
    fn fork(&self) -> ViaductGenEnv;
}

pub struct ViaductGenEnv_Companion {

}

impl ViaductGenEnv_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: EngineSchema, cfg: Config, rs: RandomSource, resolver_config: ResolverConfig) -> ViaductGenEnv { Impl::new(Schemas::new(schema), resolver_config, cfg, rs, CoordinateIndex::new(schema, rs)) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductGenEnv_Companion_Impl {
    pub schemas: Schemas,
    pub resolver_config: ResolverConfig,
    pub cfg: Config,
    pub rs: RandomSource,
    pub coordinate_index: CoordinateIndex,
    pub required_selection_set_gen: Inferred,
    pub field_resolver_value_gen: Inferred,
    pub node_resolver_value_gen: Inferred,
    pub field_resolver_executor_gen: Inferred,
    pub node_resolver_executor_gen: Inferred,
    pub variables_resolver_gen: Inferred,
    pub checker_executor_gen: Inferred,
}

impl ViaductGenEnv_Companion_Impl {
    pub fn new(schemas: Schemas, resolver_config: ResolverConfig, cfg: Config, rs: RandomSource, coordinate_index: CoordinateIndex) -> Self {
        Self { schemas, resolver_config, cfg, rs, coordinate_index, required_selection_set_gen: RequiredSelectionSetGen::new(self), field_resolver_value_gen: FieldResolverValueGen::new(self), node_resolver_value_gen: NodeResolverValueGen::new(self), field_resolver_executor_gen: FieldResolverExecutorGen::new(self), node_resolver_executor_gen: NodeResolverExecutorGen::new(self), variables_resolver_gen: VariablesResolverGen::new(self), checker_executor_gen: CheckerExecutorGen::new(self) }
    }

    pub fn fork(&self) -> ViaductGenEnv { copy(self.rs.fork()) }
}

// Kotlin line 137
pub struct ViaductGen {
    env: ViaductGenEnv,
    engine2_enabled: bool,
}

impl ViaductGen {
    pub fn new(env: ViaductGenEnv, engine2_enabled: bool) -> Self {
        Self { env, engine2_enabled }
    }

    pub fn gen_(&self) -> Viaduct {
        let field_resolver_executors = gen_field_resolver_executors();
        let node_resolver_executors = gen_node_resolver_executors();
        let field_checker_executors = gen_field_checker_executors();
        let type_checker_executors = gen_type_checker_executors();
        if self.engine2_enabled {
            todo!("translate NamedFunction at Kotlin line 148");
            field_resolver_executors.todo!("translate CallExpression at Kotlin line 157");
            field_checker_executors.todo!("translate CallExpression at Kotlin line 160");
            type_checker_executors.todo!("translate CallExpression at Kotlin line 163");
        };
        let executors = ArbitraryExecutors::new(field_resolver_executors, node_resolver_executors);
        let viaduct = StandardViaduct::Builder::new()::with_schema_configuration(SchemaConfiguration::from_schema(self.env.schemas.viaduct_schema))::with_tenant_module_injector_factory(ArbitraryExecutorCodeInjector::new(executors))::with_executor_registry_config_sources(vec![executors.module_config_source(GENERATED_TENANT_NAME)])::with_checker_executor_factory(gen_checker_executor_factory(field_checker_executors, type_checker_executors))::with_flag_manager(todo!("translate ObjectLiteralExpression at Kotlin line 176"))::build();
        let descriptor_config = GeneratedViaductDescriptorConfig::new(self.env.schemas.viaduct_schema, field_resolver_executors, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 189"), node_resolver_executors, field_checker_executors, type_checker_executors);
        return DescribedViaduct::new(viaduct, todo!("translate LambdaExpression at Kotlin line 196"));
    }

    fn gen_field_resolver_executors(&self) -> Vec<(Coordinate, FieldResolverExecutor)> { self.env.resolver_config.field_resolvers.todo!("translate CallExpression at Kotlin line 203") }

    fn gen_node_resolver_executors(&self) -> Vec<(String, NodeResolverExecutor)> { self.env.resolver_config.node_resolvers.todo!("translate CallExpression at Kotlin line 208") }

    fn gen_field_checker_executors(&self) -> HashMap<Coordinate, CheckerExecutor> { self.env.schemas.viaduct_schema.object_coordinates.todo!("translate CallExpression at Kotlin line 213").to_map() }

    fn gen_type_checker_executors(&self) -> HashMap<String, CheckerExecutor> {
        let schema = self.env.schemas.schema;
        let root_types = set_of_not_null(schema.query_type, schema.mutation_type, schema.subscription_type);
        return self.env.schemas.viaduct_schema.objects.todo!("translate CallExpression at Kotlin line 224").to_map();
    }

    fn gen_checker_executor_factory(&self, field_checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>) -> EngineCheckerExecutorFactory {
        return todo!("translate ObjectLiteralExpression at Kotlin line 237");
    }
}

pub struct ViaductGen_Companion {
    pub generated_tenant_name: String,
}

impl ViaductGen_Companion {
    pub fn new() -> Self {
        Self { generated_tenant_name: "viaduct/arbitrary/generated".to_owned() }
    }
}

// Kotlin line 252
pub fn dump(receiver: Viaduct) -> String {
    let described_viaduct = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 254").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 255"));
    return described_viaduct.descriptor().to_string();
}
