// Draft only. Source core/shared/viaductschema/src/jmh/kotlin/viaduct/graphql/schema/ViaductSchemaBenchmark.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::configs::SchemaSize;
use crate::to_graph_ql_schema::to_graph_ql_schema;

// Kotlin line 34
pub struct ViaductSchemaBenchmark {
    schema_size: Inferred,
    text_schema_file: File,
    binary_schema_file: File,
    schema_sdl: String,
    binary_schema_bytes: Vec<u8>,
}

impl ViaductSchemaBenchmark {
    pub fn new() -> Self {
        Self { schema_size: (System::getenv()["BENCHMARK_SCHEMA_SIZE".to_owned()].unwrap_or_else(|| "1000".to_owned())).to_int(), text_schema_file: todo!("derive property at Kotlin line 43"), binary_schema_file: todo!("derive property at Kotlin line 44"), schema_sdl: todo!("derive property at Kotlin line 45"), binary_schema_bytes: todo!("derive property at Kotlin line 46") }
    }

    pub fn setup(&self) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 51"));
        let rs = RandomSource::seeded(42i64);
        let graph_ql_schema = Arb::graph_ql_schema(cfg)::next(rs);
        self.schema_sdl = SchemaPrinter::new()::print(graph_ql_schema);
        self.text_schema_file = File::create_temp_file("schema".to_owned(), ".graphqls".to_owned());
        self.binary_schema_file = File::create_temp_file("schema".to_owned(), ".bschema".to_owned());
        self.text_schema_file.write_text(self.schema_sdl);
        let viaduct_schema = ViaductSchema::from_type_definition_registry(vec![self.text_schema_file]);
        let binary_out = ByteArrayOutputStream::new();
        viaduct_schema.to_binary_file(binary_out);
        self.binary_schema_bytes = binary_out.to_byte_array();
        self.binary_schema_file.write_bytes(self.binary_schema_bytes);
        File::new("/tmp/test-schema.graphqls".to_owned())::write_text(self.schema_sdl);
        File::new("/tmp/test-schema.bschema".to_owned())::write_bytes(self.binary_schema_bytes);
        println!(format!("Setup complete (schemaSize={}):", self.schema_size));
        println!(todo!("translate StringTemplateExpression at Kotlin line 77"));
        println!(todo!("translate StringTemplateExpression at Kotlin line 78"));
        println!(todo!("translate StringTemplateExpression at Kotlin line 79"));
        println!("  Files written to: /tmp/test-schema.graphqls and /tmp/test-schema.bschema".to_owned());
    }

    pub fn tear_down(&self) {
        self.text_schema_file.delete();
        self.binary_schema_file.delete();
    }

    pub fn read_test_schema_text_sdl_to_viaduct_schema(&self, bh: Blackhole) {
        let raw_schema = ViaductSchema::from_type_definition_registry(vec![self.text_schema_file]);
        bh.consume(raw_schema);
    }

    pub fn read_test_schema_sdl_text_to_graph_ql_schema(&self, bh: Blackhole) {
        let registry = SchemaParser::new()::parse(self.schema_sdl);
        let schema: GraphQLSchema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        bh.consume(schema);
    }

    pub fn read_test_schema_bin_sdl_to_viaduct_schema(&self, bh: Blackhole) {
        let schema: ViaductSchema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(self.binary_schema_bytes));
        bh.consume(schema);
    }

    pub fn read_binary_schema_to_graph_ql_schema(&self, bh: Blackhole) {
        let viaduct_schema: ViaductSchema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(self.binary_schema_bytes));
        let scalars_needed = viaduct_schema.types.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 120").todo!("translate CallExpression at Kotlin line 121").to_set();
        let schema: GraphQLSchema = viaduct_schema.to_graph_ql_schema(scalars_needed);
        bh.consume(schema);
    }
}
