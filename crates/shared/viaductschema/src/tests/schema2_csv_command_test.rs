// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/cli/Schema2CsvCommandTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::utils_062e958d::create_schema;
use crate::tests::utils_062e958d::create_schema_with_source_locations;

// Kotlin line 13
pub struct Schema2CsvCommandTest {
    temp_dir: File,
}

impl Schema2CsvCommandTest {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 20") }
    }

    pub fn set_up(&self) {
        self.temp_dir = Files::create_temp_directory("csv-test".to_owned())::to_file();
    }

    pub fn tear_down(&self) {
        self.temp_dir.delete_recursively();
    }

    fn basic_types_schema(&self) -> Inferred { create_schema(todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent()) }

    fn repeatable_directives_schema(&self) -> Inferred { create_schema(todo!("translate StringTemplateExpression at Kotlin line 65").trim_indent()) }

    fn type_wrappers_schema(&self) -> Inferred { create_schema(todo!("translate StringTemplateExpression at Kotlin line 80").trim_indent()) }

    fn tenant_schema(&self) -> Inferred { create_schema_with_source_locations(vec![todo!("translate BinaryExpression at Kotlin line 97"), todo!("translate BinaryExpression at Kotlin line 103"), todo!("translate BinaryExpression at Kotlin line 109")], todo!("translate StringTemplateExpression at Kotlin line 115").trim_indent()) }

    fn root_fields_schema(&self) -> Inferred { create_schema(todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent()) }

    pub fn generates_correct_type_rows_for_basic_types(&self) {
        let schema = basic_types_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 155");
        let content = types.to_sorted_base_content();
        assert!(content.starts_with("Tenant,Kind,IsNode,Type\n".to_owned()));
        assert!(content.contains(",OBJECT,true,User\n".to_owned()), "User should be OBJECT implementing Node".to_owned());
        assert!(content.contains(",INTERFACE,false,Node\n".to_owned()), "Node should be INTERFACE".to_owned());
        assert!(content.contains(",INPUT,false,CreateUserInput\n".to_owned()), "CreateUserInput should be INPUT".to_owned());
        assert!(content.contains(",ENUM,false,Status\n".to_owned()), "Status should be ENUM".to_owned());
        assert!(content.contains(",UNION,false,SearchResult\n".to_owned()), "SearchResult should be UNION".to_owned());
        assert!(content.contains(",SCALAR,false,DateTime\n".to_owned()), "DateTime should be SCALAR".to_owned());
    }

    pub fn handles_repeatable_directives_on_types(&self) {
        let schema = repeatable_directives_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 174");
        let dirs_content = types.to_sorted_extended_content();
        let tag_lines = dirs_content.lines().todo!("translate CallExpression at Kotlin line 179");
        assert_eq!(2, tag_lines.len(), "User should have 2 @tag directive entries".to_owned());
        assert!(tag_lines.todo!("translate CallExpression at Kotlin line 181"), "Should have identity tag".to_owned());
        assert!(tag_lines.todo!("translate CallExpression at Kotlin line 182"), "Should have core tag".to_owned());
    }

    pub fn generates_correct_field_rows_with_type_info(&self) {
        let schema = basic_types_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 190");
        let content = fields.to_sorted_base_content();
        assert!(content.starts_with("Tenant,Kind,IsNode,Type,Extension,FieldTenant,IsRoot,Field,".to_owned()));
        assert!(content.contains(",User,".to_owned()) && content.contains(",id,".to_owned()));
        assert!(content.contains(",User,".to_owned()) && content.contains(",name,".to_owned()));
        assert!(content.contains(",User,".to_owned()) && content.contains(",age,".to_owned()));
    }

    pub fn handles_repeatable_directives_on_fields(&self) {
        let schema = repeatable_directives_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 206");
        let dirs_content = fields.to_sorted_extended_content();
        let owner_lines = dirs_content.lines().todo!("translate CallExpression at Kotlin line 211");
        assert_eq!(2, owner_lines.len(), "name field should have 2 @owner directive entries".to_owned());
        assert!(owner_lines.todo!("translate CallExpression at Kotlin line 213"), "Should have user-team owner".to_owned());
        assert!(owner_lines.todo!("translate CallExpression at Kotlin line 214"), "Should have platform-team owner".to_owned());
    }

    pub fn correctly_calculates_type_wrappers(&self) {
        let schema = type_wrappers_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 220");
        let content = fields.to_sorted_base_content();
        let lines = content.lines();
        let id_line = lines.todo!("translate CallExpression at Kotlin line 227");
        let name_line = lines.todo!("translate CallExpression at Kotlin line 228");
        let tags_line = lines.todo!("translate CallExpression at Kotlin line 229");
        let friends_line = lines.todo!("translate CallExpression at Kotlin line 230");
        let nested_line = lines.todo!("translate CallExpression at Kotlin line 231");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 234") == true, "id should be non-null (!), listDepth 0".to_owned());
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 237") == true, "name should be nullable (?), listDepth 0".to_owned());
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 240") == true, "tags should be !!, listDepth 1".to_owned());
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 243") == true, "friends should be ??, listDepth 1".to_owned());
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 246") == true, "nested should be ??!, listDepth 2".to_owned());
    }

    pub fn correctly_extracts_tenant_from_source_locations(&self) {
        let schema = tenant_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 254");
        let content = types.to_sorted_base_content();
        assert!(content.contains("user,OBJECT,false,User\n".to_owned()), "User should have user module path".to_owned());
        assert!(content.contains("listing,OBJECT,false,Listing\n".to_owned()), "Listing should have listing module path".to_owned());
    }

    pub fn detects_inter_module_extensions(&self) {
        let schema = tenant_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 265");
        let content = fields.to_sorted_base_content();
        let lines = content.lines();
        let listings_line = lines.todo!("translate CallExpression at Kotlin line 271");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 275") == true, "listings should be marked as extension from pdp".to_owned());
    }

    pub fn detects_external_types(&self) {
        let schema = tenant_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 283");
        let content = fields.to_sorted_base_content();
        let lines = content.lines();
        let listings_line = lines.todo!("translate CallExpression at Kotlin line 289");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 293") == true, "listings field should have external type (Listing is in different module)".to_owned());
    }

    pub fn detects_root_fields_through_namespace_containers(&self) {
        let schema = root_fields_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 303");
        let content = fields.to_sorted_base_content();
        let lines = content.lines();
        let direct_user_line = lines.todo!("translate CallExpression at Kotlin line 309");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 311") == true, "directUser should be marked as root (IsRoot=true)".to_owned());
        let current_user_line = lines.todo!("translate CallExpression at Kotlin line 316");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 318") == true, "currentUser should be marked as root (accessible through namespaceType)".to_owned());
        let theme_line = lines.todo!("translate CallExpression at Kotlin line 323");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 325") == true, "theme should be marked as root (accessible through nested namespaceTypes)".to_owned());
        let create_user_line = lines.todo!("translate CallExpression at Kotlin line 330");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 332") == true, "createUser should be marked as root (mutation field)".to_owned());
    }

    pub fn writes_all_four_csv_files_correctly(&self) {
        let schema = basic_types_schema();
        generate_csv_files(schema, self.temp_dir);
        assert!(File::new(self.temp_dir, "types.csv".to_owned())::exists(), "types.csv should exist".to_owned());
        assert!(File::new(self.temp_dir, "typedirs.csv".to_owned())::exists(), "typedirs.csv should exist".to_owned());
        assert!(File::new(self.temp_dir, "fields.csv".to_owned())::exists(), "fields.csv should exist".to_owned());
        assert!(File::new(self.temp_dir, "fielddirs.csv".to_owned())::exists(), "fielddirs.csv should exist".to_owned());
    }

    pub fn csv_file_content_matches_sorted_table_content(&self) {
        let schema = basic_types_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 355");
        generate_csv_files(schema, self.temp_dir);
        let types_file_content = File::new(self.temp_dir, "types.csv".to_owned())::read_text();
        let type_dirs_file_content = File::new(self.temp_dir, "typedirs.csv".to_owned())::read_text();
        let fields_file_content = File::new(self.temp_dir, "fields.csv".to_owned())::read_text();
        let field_dirs_file_content = File::new(self.temp_dir, "fielddirs.csv".to_owned())::read_text();
        assert!(types_file_content.starts_with("Tenant,Kind,IsNode,Type\n".to_owned()));
        assert!(type_dirs_file_content.starts_with("Tenant,Kind,IsNode,Type,DirectiveName,AppliedDirective\n".to_owned()));
        assert!(fields_file_content.starts_with("Tenant,Kind,IsNode,Type,Extension,FieldTenant,IsRoot,Field,".to_owned()));
        assert!(field_dirs_file_content.starts_with("Tenant,Kind,IsNode,Type,Extension,FieldTenant,IsRoot,Field,".to_owned()));
        let types_row_count = types_file_content.lines().todo!("translate CallExpression at Kotlin line 372").len() - 1;
        let type_dirs_row_count = type_dirs_file_content.lines().todo!("translate CallExpression at Kotlin line 373").len() - 1;
        assert_eq!(types.rows.len(), types_row_count, "types.csv should have correct row count".to_owned());
        assert_eq!(types.rows.todo!("translate CallExpression at Kotlin line 377"), type_dirs_row_count, "typedirs.csv should have correct row count (one per directive)".to_owned());
    }

    pub fn handles_types_with_no_directives(&self) {
        let schema = basic_types_schema();
        todo!("translate DestructuringDeclaration at Kotlin line 386");
        let dirs_content = types.to_sorted_extended_content();
        assert!(dirs_content.contains(",NONE,".to_owned()), "Types without directives should have NONE entry".to_owned());
    }

    pub fn escapes_quotes_in_directive_arguments(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 398").trim_indent());
        todo!("translate DestructuringDeclaration at Kotlin line 406");
        let dirs_content = types.to_sorted_extended_content();
        assert!(dirs_content.contains("doc,".to_owned()), "Should have doc directive name".to_owned());
        assert!(dirs_content.contains("@doc(text:".to_owned()), "Should have @doc directive with text argument".to_owned());
        assert!(dirs_content.contains("User's data".to_owned()), "Should contain the directive argument value".to_owned());
    }
}
