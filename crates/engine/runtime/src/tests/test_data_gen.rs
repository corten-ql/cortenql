// Draft only. Source core/engine/runtime/src/jmh/kotlin/viaduct/engine/runtime/execution/TestDataGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::CompoundingWeight;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::config::ConfigKey;
use vd_shared_arbitrary::config::Unvalidated;
use vd_shared_arbitrary::util::as_int_range;
use vd_shared_arbitrary::arb_ext::filter_not_null;
use vd_shared_arbitrary::configs::AppliedDirectiveWeight;
use vd_shared_arbitrary::configs::DescriptionLength;
use vd_shared_arbitrary::configs::FieldSelectionWeight;
use vd_shared_arbitrary::configs::FragmentDefinitionWeight;
use vd_shared_arbitrary::configs::FragmentSpreadWeight;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::configs::InlineFragmentWeight;
use vd_shared_arbitrary::configs::InputObjectTypeSize;
use vd_shared_arbitrary::configs::ListValueSize;
use vd_shared_arbitrary::configs::MaxSelectionSetDepth;
use vd_shared_arbitrary::configs::OperationCount;
use vd_shared_arbitrary::configs::SchemaSize;
use vd_shared_arbitrary::type_type::TypeType;
use vd_shared_arbitrary::configs::TypeTypeWeights;
use vd_shared_arbitrary::util_63014771::as_document;
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_shared_graphql::graph_ql_oss_extensions::all_children;

// Kotlin line 59
#[derive(Debug, Clone, PartialEq)]
pub struct TestData {
    pub sdl: String,
    pub query: String,
    pub variables: HashMap<String, Option<KotlinAny>>,
}

impl TestData {
    pub fn new(sdl: String, query: String, variables: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { sdl, query, variables }
    }
}

pub struct TestData_Companion {

}

impl TestData_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn load_from_resources(&self, simple_name: String, prefix: String) -> TestData { TestData::new(load(format!("{}{}-schema.graphqls", prefix, simple_name)), load(format!("{}{}-query.graphql", prefix, simple_name)), todo!("translate SafeQualifiedExpression at Kotlin line 72").unwrap_or_else(|| HashMap::new())) }

    pub fn load(&self, fq_path: String) -> String { todo!("translate CallExpression at Kotlin line 78") }

    pub fn maybe_load(&self, fq_path: String) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 81") }
}

// Kotlin line 87
pub struct TestDataGen {

}

impl TestDataGen {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn main(&self, args: Vec<String>) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 93")) + (todo!("translate BinaryExpression at Kotlin line 94")) + (todo!("translate BinaryExpression at Kotlin line 95")) + (todo!("translate BinaryExpression at Kotlin line 96")) + (todo!("translate BinaryExpression at Kotlin line 97")) + (todo!("translate BinaryExpression at Kotlin line 98")) + (todo!("translate BinaryExpression at Kotlin line 100")) + (todo!("translate BinaryExpression at Kotlin line 110")) + (todo!("translate BinaryExpression at Kotlin line 111")) + (todo!("translate BinaryExpression at Kotlin line 112")) + (todo!("translate BinaryExpression at Kotlin line 113")) + (todo!("translate BinaryExpression at Kotlin line 114")) + (todo!("translate BinaryExpression at Kotlin line 115")) + (todo!("translate BinaryExpression at Kotlin line 116")) + (todo!("translate BinaryExpression at Kotlin line 117"));
        let rs = todo!("translate SafeQualifiedExpression at Kotlin line 119").unwrap_or_else(|| RandomSource::default());
        todo!("translate DestructuringDeclaration at Kotlin line 123");
        println!(todo!("translate StringTemplateExpression at Kotlin line 128"));
        let files = mk_files(rs);
        files.write(test_data);
        todo!("translate DestructuringDeclaration at Kotlin line 133");
        println!(todo!("translate StringTemplateExpression at Kotlin line 138").trim_margin());
    }

    fn mk_files(&self, rs: RandomSource) -> Files { Arb::string(8, Codepoint::alphanumeric())::todo!("translate CallExpression at Kotlin line 158")::filter_not_null()::next(rs) }

    fn mk_file(&self, path: String) -> Option<File> { File::new(path)::todo!("translate CallExpression at Kotlin line 168") }

    fn gen_test_data(&self, cfg: Config, rs: RandomSource) -> TestData {
        let schema = Arb::viaduct_schema(cfg)::next(rs);
        let inp = Arb::graph_ql_execution_input(schema, cfg)::todo!("translate CallExpression at Kotlin line 184")::next(rs);
        let sdl = SchemaPrinter::new()::print(schema.schema);
        return TestData::new(sdl, inp.query, inp.variables);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestDataGen_Files {
    pub sdl: File,
    pub query: File,
    pub variables: File,
}

impl TestDataGen_Files {
    pub fn new(sdl: File, query: File, variables: File) -> Self {
        Self { sdl, query, variables }
    }

    pub fn write(&self, data: TestData) {
        self.sdl.write_text(data.sdl);
        self.query.write_text(data.query);
        self.variables.write_text(ObjectMapper::new()::write_value_as_string(data.variables));
    }
}

// Kotlin line 194
pub struct MinQueryLength {

}

impl MinQueryLength {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 196
pub struct MinVariablesCount {

}

impl MinVariablesCount {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 198
#[derive(Debug, Clone, PartialEq)]
pub struct TestDataStats {
    pub schema_stats: HashMap<String, i32>,
    pub query_stats: HashMap<String, i32>,
}

impl TestDataStats {
    pub fn new(schema_stats: HashMap<String, i32>, query_stats: HashMap<String, i32>) -> Self {
        Self { schema_stats, query_stats }
    }

    pub fn format(&self, indent: String) -> String { todo!("translate CallExpression at Kotlin line 203") }

    fn format_map(&self, label: String, map: HashMap<String, i32>, indent: String) -> String { todo!("translate CallExpression at Kotlin line 213") }
}

pub struct TestDataStats_Companion {

}

impl TestDataStats_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, data: TestData) -> TestDataStats {
        let schema = data.sdl.as_schema;
        let doc = data.query.as_document;
        return TestDataStats::new(mk_schema_stats(data, schema), mk_query_stats(data, doc));
    }

    fn mk_schema_stats(&self, data: TestData, schema: GraphQLSchema) -> HashMap<String, i32> {
        let mut object_types = 0;
        let mut object_fields = 0;
        let mut union_types = 0;
        let mut list_typed_fields = 0;
        let mut non_null_fields = 0;
        let mut interface_types = 0;
        let mut interface_fields = 0;
        let mut enum_types = 0;
        let mut concretizations = 0;
        schema.type_map.todo!("translate CallExpression at Kotlin line 246");
        return map_of(todo!("translate BinaryExpression at Kotlin line 280"), todo!("translate BinaryExpression at Kotlin line 281"), todo!("translate BinaryExpression at Kotlin line 282"), todo!("translate BinaryExpression at Kotlin line 283"), todo!("translate BinaryExpression at Kotlin line 284"), todo!("translate BinaryExpression at Kotlin line 285"), todo!("translate BinaryExpression at Kotlin line 286"), todo!("translate BinaryExpression at Kotlin line 287"), todo!("translate BinaryExpression at Kotlin line 288"), todo!("translate BinaryExpression at Kotlin line 289"), todo!("translate BinaryExpression at Kotlin line 290"));
    }

    fn mk_query_stats(&self, data: TestData, document: Document) -> HashMap<String, i32> {
        let mut field_selections = 0;
        let mut aliased_selections = 0;
        let mut argumented_selections = 0;
        let mut fragment_spreads = 0;
        let mut inline_fragments = 0;
        let mut fragment_definitions = 0;
        let mut variable_references = 0;
        let mut variable_definitions = 0;
        let mut skip_includes = 0;
        document.all_children.todo!("translate CallExpression at Kotlin line 308");
        return map_of(todo!("translate BinaryExpression at Kotlin line 334"), todo!("translate BinaryExpression at Kotlin line 335"), todo!("translate BinaryExpression at Kotlin line 336"), todo!("translate BinaryExpression at Kotlin line 337"), todo!("translate BinaryExpression at Kotlin line 338"), todo!("translate BinaryExpression at Kotlin line 339"), todo!("translate BinaryExpression at Kotlin line 340"), todo!("translate BinaryExpression at Kotlin line 341"), todo!("translate BinaryExpression at Kotlin line 342"));
    }
}
