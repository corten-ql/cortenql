// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/Exerciser.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 12
pub fn logger() -> Inferred { LoggerFactory::get_logger(todo!("translate ClassLiteralExpression at Kotlin line 12").java) }

// Kotlin line 20
pub struct Exerciser {
    pub check: FailureCollector,
    pub class_resolver: ClassResolver,
    pub schema: ViaductSchema,
    graphql_schema: ViaductGraphQLSchema,
    pub class_loader: ClassLoader,
    full: bool,
}

impl Exerciser {
    pub fn new(check: FailureCollector, class_resolver: ClassResolver, schema: ViaductSchema, graphql_schema: ViaductGraphQLSchema, class_loader: ClassLoader) -> Self {
        Self { check, class_resolver, schema, graphql_schema, class_loader, full: todo!("derive property at Kotlin line 28") }
    }

    fn maybe_check(&self, fn_: Box<dyn Fn() -> ()>) {
        if !self.check.full { fn_() };
    }

    pub async fn exercise_generated_code_v2(&self) -> FailureCollector {
        todo!("translate ForExpression at Kotlin line 36");
        return self.check;
    }
}
