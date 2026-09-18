// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/FilteredSchemaTest.kt
use std::collections::{HashMap, HashSet};
use crate::filtered_schema::SchemaFilter;
use crate::invariants::SchemaInvariantOptions;
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use crate::tests::schema_diff::SchemaDiff;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 24
pub struct FilteredSchemaTest {

}

impl FilteredSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn never_has_args_is_recomputed_after_filtering_implementations_or_arguments(&self) {
        let registry = SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 148").trim_indent());
        let source = ViaductSchema::from_graph_ql_schema(UnExecutableSchemaGenerator::make_un_executable_schema(registry));
        let without_implementations = source.filter(todo!("translate ObjectLiteralExpression at Kotlin line 156"));
        let without_arguments = source.filter(todo!("translate ObjectLiteralExpression at Kotlin line 159"));
        let source_interface = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 163");
        todo!("translate ForExpression at Kotlin line 164");
    }

    pub fn compare_noop_filtered_test_schema_against_expected_result(&self) {
        let noop_filtered_schema = filter_schema(unfiltered_test_schema, NoopSchemaFilter::new());
        SchemaDiff::new(unfiltered_test_schema, noop_filtered_schema)::diff()::assert_empty("\n".to_owned());
    }

    pub fn invariant_checks_on_filtered_test_schema_with_schema_invarient_options_empty_types(&self) {
        let schema_filter_producing_empty_types = EmptyTypesSchemaFilter::new();
        todo!("translate TryExpression at Kotlin line 184");
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 195")::assert_empty("\n".to_owned());
    }

    pub fn invariant_checks_on_filtered_test_schema(&self) {
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 211")::assert_empty("\n".to_owned());
    }

    pub fn compare_filtered_test_schema_against_expected_result(&self) {
        let filtered_schema = filter_schema(unfiltered_test_schema, SuffixSchemaFilter::new("Remove".to_owned(), "Keep".to_owned()));
        assert_false(SchemaDiff::new(unfiltered_test_schema, filtered_schema)::diff()::is_empty, "Unfiltered schema should be different from filtered schema".to_owned());
        let expected_registry = SchemaParser::new()::parse(filtered_test_schema_string);
        let expected_graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(expected_registry);
        let expected_filtered_schema = ViaductSchema::from_graph_ql_schema(expected_graph_ql_schema);
        SchemaDiff::new(expected_filtered_schema, filtered_schema)::diff()::assert_empty("\n".to_owned());
    }

    pub fn test_unfiltered_def(&self) {
        let filtered_schema = filter_schema(unfiltered_test_schema, SuffixSchemaFilter::new("Remove".to_owned(), "Keep".to_owned()));
        let filtered_enum = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 234");
        filtered_enum.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 235"));
        let filtered_enum_value = filtered_enum.values.todo!("translate CallExpression at Kotlin line 237");
        filtered_enum_value.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 238"));
        let filtered_input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 240");
        filtered_input.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 241"));
        let filtered_obj = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 243");
        filtered_obj.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 244"));
        let filtered_field = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 246");
        filtered_field.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 247"));
        let filtered_arg = filtered_field.args.todo!("translate CallExpression at Kotlin line 249");
        filtered_arg.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 250"));
        let filtered_union = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 252");
        filtered_union.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 253"));
        let filtered_interface = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 255");
        filtered_interface.check_unfiltered_def(todo!("translate ClassLiteralExpression at Kotlin line 256"));
    }

    pub fn test_interface_possible_object_types_for_two_level_inheritance(&self) {
        assert_eq!(set_of("OA".to_owned(), "OB".to_owned()), todo!("translate PostfixExpression at Kotlin line 263").possible_object_types.todo!("translate CallExpression at Kotlin line 265").to_set());
        let filtered_schema = filter_schema(unfiltered_test_schema, SuffixSchemaFilter::new("Remove".to_owned(), "Keep".to_owned()));
        assert_eq!(set_of("OA".to_owned(), "OB".to_owned()), todo!("translate PostfixExpression at Kotlin line 271").possible_object_types.todo!("translate CallExpression at Kotlin line 273").to_set());
        assert_eq!(vec![], todo!("translate PostfixExpression at Kotlin line 278").possible_object_types.todo!("translate CallExpression at Kotlin line 278"));
    }

    pub fn test_unwrap_all_for_one_layer(&self) {
        let filtered_schema = filter_schema(unfiltered_test_schema, SuffixSchemaFilter::new("Remove".to_owned(), "Keep".to_owned()));
        test_unwrap_all(unfiltered_test_schema, filtered_schema);
    }

    pub fn test_unwrap_all_for_two_layers(&self) {
        let filtered_schema = filter_schema(filter_schema(unfiltered_test_schema, SuffixSchemaFilter::new("Remove".to_owned(), "Keep".to_owned())), NoopSchemaFilter::new());
        test_unwrap_all(unfiltered_test_schema, filtered_schema);
    }

    pub fn include_field_arg_drops_individual_args_while_keeping_the_field(&self) {
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 301");
        let filtered_schema = filter_schema(unfiltered_test_schema, filter);
        let object_keep = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 318");
        let field_c = todo!("translate PostfixExpression at Kotlin line 319");
        assert!(field_c.has_args, "field c should still have args after dropping a1".to_owned());
        let arg_names = field_c.args.todo!("translate CallExpression at Kotlin line 322");
        assert_false(todo!("translate BinaryExpression at Kotlin line 323"), "a1 should have been excluded by includeFieldArg".to_owned());
        assert!(todo!("translate BinaryExpression at Kotlin line 324"), "a2 should be retained since includeFieldArg returned true for it".to_owned());
    }

    pub fn include_field_arg_field_persists_even_when_all_its_args_are_filtered_out(&self) {
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 330");
        let filtered_schema = filter_schema(unfiltered_test_schema, filter);
        let object_keep = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 347");
        let field_c = object_keep.field("c".to_owned());
        assert_false(field_c == None, "field c should still exist even when all its args are filtered out".to_owned());
        assert!(todo!("translate PostfixExpression at Kotlin line 351").args.is_empty(), "field c should have no args after all are filtered out".to_owned());
    }

    pub fn test_unwrap_all(&self, unfiltered_schema: ViaductSchema, filtered_schema: ViaductSchema) {
        let checker = FailureCollector::new();
        todo!("translate ForExpression at Kotlin line 359");
        todo!("translate ForExpression at Kotlin line 362");
        checker.assert_empty("\n".to_owned());
    }

    pub fn check_unwrapping(&self, unfiltered_def: Def, filtered_def: Def) {
        is_same_instance_as(unfiltered_def, filtered_def.unwrap_all(), "UNWRAP_WORKS".to_owned());
        todo!("translate WhenExpression at Kotlin line 376");
    }

    fn check_unfiltered_def(&self, expected_unfiltered_def_class: KClass<Def>) {
        assert!(expected_unfiltered_def_class.is_instance(self.unfiltered_def));
        assert_eq!(self.name, self.unfiltered_def.name);
    }
}

pub struct FilteredSchemaTest_Companion {
    pub unfiltered_test_schema: ViaductSchema,
    test_schema_string: String,
    filtered_test_schema_string: String,
}

impl FilteredSchemaTest_Companion {
    pub fn new() -> Self {
        Self { unfiltered_test_schema: todo!("derive property at Kotlin line 26"), test_schema_string: todo!("translate StringTemplateExpression at Kotlin line 29").trim_indent(), filtered_test_schema_string: todo!("translate StringTemplateExpression at Kotlin line 94").trim_indent() }
    }

    fn filter_schema(&self, schema: ViaductSchema, filter: SchemaFilter, schema_invariant_options: SchemaInvariantOptions) -> Inferred { schema.filter(filter, schema_invariant_options) }

    pub fn load_schema(&self) {
        let registry = SchemaParser::new()::parse(self.test_schema_string);
        let graph_ql_schema = UnExecutableSchemaGenerator::make_un_executable_schema(registry);
        self.unfiltered_test_schema = ViaductSchema::from_graph_ql_schema(graph_ql_schema);
    }
}

// Kotlin line 411
pub struct EmptyTypesSchemaFilter {

}

impl EmptyTypesSchemaFilter {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn include_type_def(&self, type_def: TypeDef) -> bool { true }

    pub fn include_field(&self, field: Field) -> Inferred { todo!("translate IsExpression at Kotlin line 414") }

    pub fn include_enum_value(&self, enum_value: EnumValue) -> bool { true }

    pub fn include_super(&self, record: OutputRecord, super_interface: Interface) -> bool { true }
}

// Kotlin line 424
pub struct SuffixSchemaFilter {
    suffix_to_filter: String,
    super_suffix: String,
}

impl SuffixSchemaFilter {
    pub fn new(suffix_to_filter: String, super_suffix: String) -> Self {
        Self { suffix_to_filter, super_suffix }
    }

    pub fn include_type_def(&self, type_def: TypeDef) -> Inferred { !type_def.name.ends_with(self.suffix_to_filter) }

    pub fn include_field(&self, field: Field) -> Inferred { !field.name.ends_with(self.suffix_to_filter) }

    pub fn include_enum_value(&self, enum_value: EnumValue) -> Inferred { !enum_value.name.ends_with(self.suffix_to_filter) }

    pub fn include_super(&self, record: OutputRecord, super_interface: Interface) -> Inferred { super_interface.name.ends_with(self.super_suffix) }
}
