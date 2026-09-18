// Draft only. Source core/shared/viaductschema/src/jmh/kotlin/viaduct/graphql/schema/LargeSchema4Benchmark.kt
use std::collections::{HashMap, HashSet};
use crate::to_graph_ql_schema::to_graph_ql_schema;

// Kotlin line 24
pub struct LargeSchema4Benchmark {
    schema_found: bool,
    benchmark_data: Option<LargeSchemaBenchmarkData>,
}

impl LargeSchema4Benchmark {
    pub fn new() -> Self {
        Self { schema_found: false, benchmark_data: None }
    }

    pub fn setup(&self) {
        let schema = LargeSchemaBenchmarkHelper::load_zipped_schema("4".to_owned());
        if schema == None {
            println!("large-schema-4 not found in classpath. Skipping benchmarks.".to_owned());
            self.schema_found = false;
            return;
        };
        self.schema_found = true;
        self.benchmark_data = LargeSchemaBenchmarkHelper::prepare_benchmark_data(schema, "large-schema-4".to_owned());
    }

    pub fn tear_down(&self) {
        todo!("translate SafeQualifiedExpression at Kotlin line 61");
    }

    pub fn read_large_schema4_text_sdl_to_viaduct_schema(&self, bh: Blackhole) {
        let data = self.benchmark_data.unwrap_or_else(|| return);
        let raw_schema = ViaductSchema::from_type_definition_registry(vec![data.text_schema_file]);
        bh.consume(raw_schema);
    }

    pub fn read_large_schema4_sdl_text_to_graph_ql_schema(&self, bh: Blackhole) {
        let data = self.benchmark_data.unwrap_or_else(|| return);
        let registry = SchemaParser::new()::parse(data.schema_sdl);
        let schema: GraphQLSchema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        bh.consume(schema);
    }

    pub fn read_large_schema4_bin_to_viaduct_schema(&self, bh: Blackhole) {
        let data = self.benchmark_data.unwrap_or_else(|| return);
        let schema: ViaductSchema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(data.binary_schema_bytes));
        bh.consume(schema);
    }

    pub fn read_large_schema4_bin_to_graph_ql_schema(&self, bh: Blackhole) {
        let data = self.benchmark_data.unwrap_or_else(|| return);
        let viaduct_schema: ViaductSchema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(data.binary_schema_bytes));
        let scalars_needed = viaduct_schema.types.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 92").todo!("translate CallExpression at Kotlin line 93").to_set();
        let schema: GraphQLSchema = viaduct_schema.to_graph_ql_schema(scalars_needed);
        bh.consume(schema);
    }
}
