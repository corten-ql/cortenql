// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLExecutionInputs.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::engine_value_conv::EngineValueConv;
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 22
pub fn graph_ql_execution_input(receiver: Companion, schema: EngineSchema, cfg: Config) -> Arb<ExecutionInput> { Arb::graph_ql_document(schema, cfg)::todo!("translate CallExpression at Kotlin line 32") }

// Kotlin line 36
pub fn graph_ql_execution_input(receiver: Companion, schema: EngineSchema, doc: Document, cfg: Config) -> Arb<ExecutionInput> { todo!("translate CallExpression at Kotlin line 47") }

// Kotlin line 51
pub struct GraphQLExecutionInputGen {
    pub schema: EngineSchema,
    pub cfg: Config,
    pub rs: RandomSource,
    ir_gen: Inferred,
}

impl GraphQLExecutionInputGen {
    pub fn new(schema: EngineSchema, cfg: Config, rs: RandomSource) -> Self {
        Self { schema, cfg, rs, ir_gen: IRGen::new(schema, 0.0, cfg, rs) }
    }

    pub fn gen_(&self, doc: Document) -> ExecutionInput {
        let operations = doc.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 59").java);
        let operation = Arb::of(operations)::next(self.rs);
        let operation_name: Option<String> = if operations.len() == 1 && self.rs.sample_weight(self.cfg[AnonymousOperationWeight]) {
            None;
        } else {
            operation.name;
        };
        let variables = operation.variable_definitions.todo!("translate CallExpression at Kotlin line 69");
        return ExecutionInput::new_execution_input()::query(AstPrinter::print_ast(doc))::todo!("translate CallExpression at Kotlin line 86")::variables(variables)::build();
    }
}
