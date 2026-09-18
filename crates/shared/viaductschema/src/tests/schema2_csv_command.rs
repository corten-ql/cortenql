// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/cli/Schema2CsvCommand.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::utils::unparse_wrappers;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 23
pub struct Schema2CsvCommand {
    project_directory: Inferred,
    output_path: Inferred,
}

impl Schema2CsvCommand {
    pub fn new() -> Self {
        Self { project_directory: todo!("derive property at Kotlin line 134"), output_path: todo!("derive property at Kotlin line 142") }
    }

    pub fn run(&self) {
        let schema = load_schema(self.project_directory.to_path());
        todo!("translate DestructuringDeclaration at Kotlin line 152");
        types.write_to(self.output_path);
        fields.write_to(self.output_path);
        echo(todo!("translate StringTemplateExpression at Kotlin line 155"));
    }

    fn load_schema(&self, input_path: Path) -> ViaductSchema {
        let urls = find_graph_ql_files(input_path);
        let reader = MultiSourceReader::new_multi_source_reader()::todo!("translate CallExpression at Kotlin line 160")::track_data(true)::build();
        let registry = SchemaParser::new()::parse(reader)::todo!("translate CallExpression at Kotlin line 166");
        return ViaductSchema::from_type_definition_registry(registry);
    }

    fn find_graph_ql_files(&self, input_path: Path) -> Vec<URL> { Files::find(input_path, 100, GRAPHQL_FILE_FILTER)::todo!("translate CallExpression at Kotlin line 175")::to_list() }

    fn make_tables(&self, schema: ViaductSchema) -> (CsvTable, CsvTable) { generate_csv_tables(schema) }
}

pub struct Schema2CsvCommand_Companion {
    graphql_file_filter: Inferred,
}

impl Schema2CsvCommand_Companion {
    pub fn new() -> Self {
        Self { graphql_file_filter: todo!("translate ObjectLiteralExpression at Kotlin line 181") }
    }
}

// Kotlin line 194
pub fn csv_quote_pattern() -> Inferred { Regex::new("[\"]".to_owned()) }

// Kotlin line 199
pub fn escape_for_csv(text: String) -> String { CSV_QUOTE_PATTERN::replace(text, "\"\"".to_owned()) }

// Kotlin line 204
pub fn format_directive_for_csv(applied_dir: AppliedDirective<KotlinAny>) -> String {
    let dir_text = applied_dir.to_string();
    let quoted_dir_text = escape_for_csv(dir_text);
    return todo!("translate StringTemplateExpression at Kotlin line 211");
}

// Kotlin line 214
pub fn format_directives_for_csv(applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Vec<String> {
    if applied_directives.is_empty() {
        return vec!["NONE,".to_owned()];
    };
    return applied_directives.todo!("translate CallExpression at Kotlin line 225");
}

// Kotlin line 230
#[derive(Debug, Clone, PartialEq)]
pub struct CsvRow {
    pub base_data: String,
    pub extended_data: Vec<String>,
}

impl CsvRow {
    pub fn new(base_data: String, extended_data: Vec<String>) -> Self {
        Self { base_data, extended_data }
    }
}

// Kotlin line 238
#[derive(Debug, Clone, PartialEq)]
pub struct CsvTable {
    pub base_name: String,
    pub base_headers: String,
    pub extended_headers: String,
    pub rows: Vec<CsvRow>,
}

impl CsvTable {
    pub fn new(base_name: String, base_headers: String, extended_headers: String, rows: Vec<CsvRow>) -> Self {
        Self { base_name, base_headers, extended_headers, rows }
    }

    pub fn write_to(&self, output_dir: File) {
        let out = LfPrintStream::new(FileOutputStream::new(File::new(output_dir, format!("{}s.csv", self.base_name))));
        out.println!(self.base_headers);
        todo!("translate ForExpression at Kotlin line 254");
        out.close();
        let out_dir = LfPrintStream::new(FileOutputStream::new(File::new(output_dir, format!("{}dirs.csv", self.base_name))));
        out_dir.println!(format!("{},{}", self.base_headers, self.extended_headers));
        todo!("translate ForExpression at Kotlin line 261");
        out_dir.close();
    }

    pub fn to_sorted_base_content(&self) -> String {
        let sorted_rows = self.rows.todo!("translate CallExpression at Kotlin line 274");
        return todo!("translate CallExpression at Kotlin line 275");
    }

    pub fn to_sorted_extended_content(&self) -> String {
        let sorted_entries = self.rows.todo!("translate CallExpression at Kotlin line 288").sorted();
        return todo!("translate CallExpression at Kotlin line 291");
    }
}

// Kotlin line 302
pub fn generate_csv_tables(schema: ViaductSchema) -> (CsvTable, CsvTable) {
    let path_computer = ModulePathComputer::new(schema);
    let root_fields = schema.collect_all_root_fields();
    let types = vec![];
    let fields = vec![];
    todo!("translate ForExpression at Kotlin line 319");
    let type_headers = "Tenant,Kind,IsNode,Type".to_owned();
    let field_headers = format!("{},Extension,FieldTenant,IsRoot,Field,FieldBaseTenant,FieldBaseKind,IsExternal,", type_headers) + "FieldBase,FieldWrappers,FieldListDepth".to_owned();
    let extended_headers = "DirectiveName,AppliedDirective".to_owned();
    return Pair::new(CsvTable::new("type".to_owned(), type_headers, extended_headers, types), CsvTable::new("field".to_owned(), field_headers, extended_headers, fields));
}

// Kotlin line 363
pub fn generate_csv_files(schema: ViaductSchema, output_dir: File) {
    todo!("translate DestructuringDeclaration at Kotlin line 373");
    types.write_to(output_dir);
    fields.write_to(output_dir);
}
