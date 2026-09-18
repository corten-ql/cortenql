// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/ExecutionBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::configs::ExplicitNullValueWeight;
use vd_shared_arbitrary::graph_ql_runtime_wirings::arb_runtime_wiring;

// Kotlin line 29
pub struct ExecutionBenchmark {
    type_: Option<Type>,
    simple: Fixture,
    extra_large2: Fixture,
}

impl ExecutionBenchmark {
    pub fn new() -> Self {
        Self { type_: None, simple: todo!("derive property at Kotlin line 72"), extra_large2: todo!("derive property at Kotlin line 73") }
    }

    pub fn setup(&self) {
        self.simple = Fixture::new(TestData::new("type Query { x:Int }".to_owned(), "{ x }".to_owned()), todo!("translate PostfixExpression at Kotlin line 77"));
        self.extra_large2 = Fixture::new(TestData::load_from_resources("extra-large-2".to_owned()), todo!("translate PostfixExpression at Kotlin line 78"));
    }

    pub fn simple(&self, black_hole: Blackhole) {
        black_hole.consume(self.simple.execute());
    }

    pub fn extra_large2(&self, black_hole: Blackhole) {
        black_hole.consume(self.extra_large2.execute());
    }
}

pub struct ExecutionBenchmark_Fixture {
    pub data: TestData,
    pub type_: Type,
    pub wiring: Inferred,
    pub schema: Inferred,
    pub gql: Inferred,
    pub input: Inferred,
}

impl ExecutionBenchmark_Fixture {
    pub fn new(data: TestData, type_: Type) -> Self {
        Self { data, type_, wiring: arb_runtime_wiring(data.sdl, 0, Config::default + (todo!("translate BinaryExpression at Kotlin line 43"))), schema: create_schema(data.sdl, self.wiring), gql: todo!("translate WhenExpression at Kotlin line 46"), input: create_execution_input(self.schema, data.query, data.variables, MockFlagManager::enabled) }
    }

    pub fn execute(&self) -> ExecutionResult { todo!("translate CallExpression at Kotlin line 58") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionBenchmark_Type {
    GJ,
    MODERN
}
