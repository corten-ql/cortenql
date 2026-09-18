// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLRuntimeWirings.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::engine_value_conv::EngineValueConv;
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::config::Config;
use crate::random_source_ext::sample_weight;

// Kotlin line 32
pub fn arb_runtime_wiring(sdl: String, seed: i64, cfg: Config) -> RuntimeWiring { ArbRuntimeWiringGen::new(sdl, seed, cfg)::gen_() }

// Kotlin line 52
pub struct ArbRuntimeWiringGen {
    pub sdl: String,
    seed: i64,
    cfg: Config,
    schema: Inferred,
    hash: i64,
    hash: i64,
    hash: i64,
    hash: i64,
    hash: i64,
    hash: i64,
}

impl ArbRuntimeWiringGen {
    pub fn new(sdl: String, seed: i64, cfg: Config) -> Self {
        Self { sdl, seed, cfg, schema: viaduct.engine.api.EngineSchema::new(sdl.as_schema), hash: todo!("derive property at Kotlin line 174"), hash: todo!("derive property at Kotlin line 176"), hash: todo!("derive property at Kotlin line 178"), hash: todo!("derive property at Kotlin line 180"), hash: todo!("derive property at Kotlin line 182"), hash: todo!("derive property at Kotlin line 184") }
    }

    pub fn gen_(&self) -> RuntimeWiring {
        let wb = RuntimeWiring::new_runtime_wiring();
        self.schema.schema.type_map.values.todo!("translate CallExpression at Kotlin line 61");
        return wb.build();
    }

    fn gen_type_resolver(&self, wb: Builder, type_: GraphQLCompositeType) {
        wb.todo!("translate CallExpression at Kotlin line 76");
    }

    fn gen_data_fetcher(&self, wb: Builder, type_: GraphQLObjectType) {
        wb.todo!("translate CallExpression at Kotlin line 95");
    }

    fn maybe_throw_resolver_exception(&self, rs: RandomSource) {
        if rs.sample_weight(self.cfg[ResolverExceptionWeight]) {
            todo!("map exception to Result at Kotlin line 110");
        };
    }

    fn gen_value(&self, ir_gen: IRGen, type_: GraphQLOutputType, rs: RandomSource) -> Option<KotlinAny> {
        if todo!("translate IsExpression at Kotlin line 119") && rs.sample_weight(self.cfg[NullNonNullableWeight]) {
            return None;
        };
        if todo!("translate IsExpression at Kotlin line 122") && rs.sample_weight(self.cfg[ExplicitNullValueWeight]) {
            return None;
        };
        let unwrapped_type = if todo!("translate IsExpression at Kotlin line 126") { GraphQLTypeUtil::unwrap_one_as(type_) } else { type_ };
        return todo!("translate WhenExpression at Kotlin line 127");
    }

    fn salted_random(&self, salt: i64) -> RandomSource { RandomSource::seeded(todo!("translate BinaryExpression at Kotlin line 172")) }
}

// Kotlin line 188
pub struct ResolverInjectedException {

}

impl ResolverInjectedException {
    pub fn new() -> Self {
        Self {  }
    }
}
