// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/binary/cli/CLI.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use crate::graph_ql_schema_extra_diff::GraphQLSchemaExtraDiff;
use crate::gj_schema::gj_schema_from_registry;
use crate::read_files::read_types_from_ur_ls;
use crate::to_graph_ql_schema::to_graph_ql_schema;
use crate::tests::schema_diff::SchemaDiff;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 49
pub fn main(args: Vec<String>) -> Inferred { CLI::new()::subcommands(MmWriteCommand::new(), MmLoadTimeCommand::new(), MmAccessTimeCommand::new(), MmLoadNoGJCommand::new(), MmDiffCommand::new(), BinaryDiffCommand::new())::main(args) }

// Kotlin line 61
pub struct CLI {

}

impl CLI {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 63
pub struct MmWriteCommand {
    project_directory: Inferred,
}

impl MmWriteCommand {
    pub fn new() -> Self {
        Self { project_directory: todo!("derive property at Kotlin line 68") }
    }

    pub fn run(&self) {
        let schema = read_gj_schema(self.project_directory.to_path());
        schema.to_binary_file(FileOutputStream::new(System::get_property("user.home".to_owned()) + "/schema.bgql".to_owned()));
    }
}

// Kotlin line 83
pub struct Library {
    pub file: File,
}

impl Library {
    pub fn new(file: File) -> Self {
        Self { file }
    }
}

pub struct Library_GraphqlJ {
    pub file: File,
}

impl Library_GraphqlJ {
    pub fn new(file: File) -> Self {
        Self { file }
    }
}

pub struct Library_BinGQL {
    pub file: File,
}

impl Library_BinGQL {
    pub fn new(file: File) -> Self {
        Self { file }
    }
}

// Kotlin line 91
pub struct MmLoadTimeCommand {
    project_directory: Inferred,
    use_bin_gql: Inferred,
    b2g: Inferred,
    count: Inferred,
}

impl MmLoadTimeCommand {
    pub fn new() -> Self {
        Self { project_directory: todo!("derive property at Kotlin line 96"), use_bin_gql: todo!("derive property at Kotlin line 102"), b2g: todo!("derive property at Kotlin line 103"), count: todo!("derive property at Kotlin line 105") }
    }

    pub fn run(&self) {
        let rt = Runtime::get_runtime();
        rt.gc();
        println!(todo!("translate StringTemplateExpression at Kotlin line 110"));
        let mut schema: Option<KotlinAny>;
        todo!("translate CallExpression at Kotlin line 113");
    }
}

// Kotlin line 137
#[derive(Debug, Clone, PartialEq)]
pub struct Counters {
    pub types: i32,
    pub members: i32,
    pub supers: i32,
    pub unions: i32,
    pub fields: i32,
    pub values: i32,
    pub args: i32,
}

impl Counters {
    pub fn new(types: i32, members: i32, supers: i32, unions: i32, fields: i32, values: i32, args: i32) -> Self {
        Self { types, members, supers, unions, fields, values, args }
    }
}

// Kotlin line 147
pub struct MmAccessTimeCommand {
    project_directory: Inferred,
    use_bin_gql: Inferred,
    count: Inferred,
    no_gj: Inferred,
}

impl MmAccessTimeCommand {
    pub fn new() -> Self {
        Self { project_directory: todo!("derive property at Kotlin line 152"), use_bin_gql: todo!("derive property at Kotlin line 158"), count: todo!("derive property at Kotlin line 160"), no_gj: todo!("derive property at Kotlin line 161") }
    }

    pub fn run(&self) {
        if self.use_bin_gql {
            run_viaduct_schema(ViaductSchema::from_binary_file(FileInputStream::new(System::get_property("user.home".to_owned()) + "/schema.bgql".to_owned())));
        } else {
            if self.no_gj {
                run_graph_ql_java(todo!("translate PostfixExpression at Kotlin line 168"));
            } else {
                run_viaduct_schema(read_gj_schema(todo!("translate PostfixExpression at Kotlin line 170").to_path()));
            };
        };
    }

    fn run_viaduct_schema(&self, schema: ViaductSchema) {
        let counters = Counters::new();
        traverse(schema, counters);
        let time = todo!("translate CallExpression at Kotlin line 178");
        counters.todo!("translate CallExpression at Kotlin line 183");
    }

    fn traverse(&self, schema: ViaductSchema, counters: Counters) -> Inferred { counters.todo!("translate CallExpression at Kotlin line 192") }

    fn run_graph_ql_java(&self, input: File) {
        let urls = viaduct_files(input.to_path());
        let registry = read_types_from_ur_ls(urls).todo!("translate CallExpression at Kotlin line 242");
        let gql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        let type_defs = gql_schema.all_types_as_list;
        let mut types = 0;
        let mut members = 0;
        let mut supers = 0;
        let mut unions = 0;
        let mut fields = 0;
        let mut values = 0;
        let mut args = 0;
        let time = todo!("translate CallExpression at Kotlin line 256");
        println!(format!("[NoGJ] Time (ms): {}", time));
        println!(format!("Types: {}, Members: {}, Supers: {}, Unions: {}, Fields: {}, Values: {}, Args: {}", types, members, supers, unions, fields, values, args));
    }
}

// Kotlin line 322
pub struct MmLoadNoGJCommand {
    input: Inferred,
    count: Inferred,
}

impl MmLoadNoGJCommand {
    pub fn new() -> Self {
        Self { input: todo!("derive property at Kotlin line 327"), count: todo!("derive property at Kotlin line 334") }
    }

    pub fn run(&self) {
        let rt = Runtime::get_runtime();
        rt.gc();
        println!(todo!("translate StringTemplateExpression at Kotlin line 339"));
        let mut schema: Option<GraphQLSchema>;
        todo!("translate CallExpression at Kotlin line 341");
    }
}

// Kotlin line 367
pub struct MmDiffCommand {
    project_directory: Inferred,
}

impl MmDiffCommand {
    pub fn new() -> Self {
        Self { project_directory: todo!("derive property at Kotlin line 372") }
    }

    pub fn run(&self) {
        let checker = FailureCollector::new();
        todo!("translate DestructuringDeclaration at Kotlin line 385");
        let binary_file_path = System::get_property("user.home".to_owned()) + "/schema.bgql".to_owned();
        expected.to_binary_file(FileOutputStream::new(binary_file_path));
        let actual = ViaductSchema::from_binary_file(FileInputStream::new(binary_file_path));
        check_viaduct_schema_invariants(actual, checker);
        SchemaDiff::new(expected, actual, checker)::diff();
        println!("Testing toGraphQLSchema round-trip...".to_owned());
        let expected_graph_ql_schema = SchemaGenerator::new()::make_executable_schema(registry, RuntimeWiring::mocked_wiring);
        let scalars_needed = expected.types.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 410").todo!("translate CallExpression at Kotlin line 411").to_set();
        todo!("translate TryExpression at Kotlin line 414");
        if checker.is_empty {
            println!("✓ Schemas match - no differences found and all invariants satisfied".to_owned());
        } else {
            println!("✗ Problems found:".to_owned());
            println!(checker.join_to_string("\n".to_owned()));
            kotlin.system.exit_process(1);
        };
    }
}

// Kotlin line 437
pub struct BinaryDiffCommand {
    expected_binary_schema_file: Inferred,
    actual_binary_schema_file: Inferred,
    ignore_source_locations: Inferred,
    ignore_extension_structure: Inferred,
    ignore_repeated_query_scope_directives: Inferred,
}

impl BinaryDiffCommand {
    pub fn new() -> Self {
        Self { expected_binary_schema_file: todo!("derive property at Kotlin line 442"), actual_binary_schema_file: todo!("derive property at Kotlin line 445"), ignore_source_locations: todo!("derive property at Kotlin line 448"), ignore_extension_structure: todo!("derive property at Kotlin line 451"), ignore_repeated_query_scope_directives: todo!("derive property at Kotlin line 454") }
    }

    pub fn run(&self) {
        let expected = ViaductSchema::from_binary_file(FileInputStream::new(self.expected_binary_schema_file));
        let actual = ViaductSchema::from_binary_file(FileInputStream::new(self.actual_binary_schema_file));
        let checker = FailureCollector::new();
        check_viaduct_schema_invariants(actual, checker);
        SchemaDiff::new(expected, actual, checker, !self.ignore_source_locations, !self.ignore_extension_structure, !self.ignore_repeated_query_scope_directives)::diff();
        checker.assert_empty("\n".to_owned());
        println!("Schemas match: ".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 476") + todo!("translate StringTemplateExpression at Kotlin line 477"));
    }
}

// Kotlin line 482
fn read_gj_schema(input_path: Path) -> SchemaWithData {
    todo!("translate DestructuringDeclaration at Kotlin line 483");
    return schema;
}

// Kotlin line 487
fn read_gj_schema_with_registry(input_path: Path) -> (SchemaWithData, TypeDefinitionRegistry) {
    let reader = MultiSourceReader::new_multi_source_reader()::todo!("translate CallExpression at Kotlin line 489")::track_data(true)::build();
    let registry = SchemaParser::new()::parse(reader)::todo!("translate CallExpression at Kotlin line 497");
    return todo!("translate BinaryExpression at Kotlin line 500");
}

// Kotlin line 503
fn viaduct_files(input_path: Path) -> Vec<URL> { Files::find(input_path, 100, viaduct_filter)::todo!("translate CallExpression at Kotlin line 503")::to_list() }

// Kotlin line 505
pub fn viaduct_filter() -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 505") }
