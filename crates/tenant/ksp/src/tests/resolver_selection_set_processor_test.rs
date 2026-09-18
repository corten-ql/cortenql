// Draft only. Source core/tenant/ksp/src/test/kotlin/viaduct/ksp/validation/ResolverSelectionSetProcessorTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 26
pub const TEST_FRAGMENTS_OUTPUT_FILE: &'static str = "resolver-extracted-fragments";

// Kotlin line 28
pub struct ResolverSelectionSetProcessorTest {

}

impl ResolverSelectionSetProcessorTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ResolverSelectionSetProcessorTest_GetResolverSelectionSetSpecs {
    processor: Inferred,
}

impl ResolverSelectionSetProcessorTest_GetResolverSelectionSetSpecs {
    pub fn new() -> Self {
        Self { processor: todo!("translate CallExpression at Kotlin line 31") }
    }

    fn create_mock_ks_name(&self, value: String) -> Inferred { todo!("translate CallExpression at Kotlin line 37") }

    fn create_mock_value_argument(&self, arg_name: String, value: KotlinAny) -> Inferred { todo!("translate CallExpression at Kotlin line 44") }

    fn create_mock_resolver_annotation(&self, arguments: Vec<KSValueArgument>) -> Inferred { todo!("translate CallExpression at Kotlin line 50") }

    fn create_mock_class_declaration(&self, package_name: String, class_name: String, annotations: Vec<KSAnnotation>, type_name: String, nested_declarations: Vec<KSClassDeclaration>) -> KSClassDeclaration {
        let mock_type_name_arg = todo!("translate CallExpression at Kotlin line 62");
        let mock_resolver_for_annotation = todo!("translate CallExpression at Kotlin line 67");
        let mock_base_class = todo!("translate CallExpression at Kotlin line 72");
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 76");
        return todo!("translate CallExpression at Kotlin line 82");
    }

    pub fn returns_empty_list_when_no_resolver_annotation_present(&self) {
        let mock_declaration = todo!("translate CallExpression at Kotlin line 94");
        let result = todo!("translate CallExpression at Kotlin line 99");
        assert!(result == None);
    }

    pub fn throws_illegal_argument_exception_when_multiple_resolver_annotations_present(&self) {
        let mock_annotation1 = create_mock_resolver_annotation(vec![]);
        let mock_annotation2 = create_mock_resolver_annotation(vec![]);
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation1, mock_annotation2));
        todo!("translate CallExpression at Kotlin line 117");
    }

    pub fn extracts_variables_from_resolver_annotation(&self) {
        let longhand_fragment = "fragment Main on User { id }".to_owned();
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), longhand_fragment);
        let unset = VARIABLE_UNSET_STRING_VALUE;
        let mock_var_annotation = todo!("translate CallExpression at Kotlin line 130");
        let mock_variables_arg = create_mock_value_argument("variables".to_owned(), vec![mock_var_annotation]);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg, mock_variables_arg]);
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation), "User".to_owned());
        let result = todo!("translate CallExpression at Kotlin line 159");
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 163").fragments.len());
        assert_eq!(longhand_fragment, result.fragments[0].fragment);
        assert_eq!(1, result.variables.len());
        assert_eq!("myVar".to_owned(), result.variables[0].name);
        assert_eq!("foo.bar".to_owned(), result.variables[0].from_object_field);
        assert_eq!(None, result.variables[0].from_query_field);
        assert_eq!(None, result.variables[0].from_argument);
    }

    pub fn skips_empty_fragments(&self) {
        let mock_argument = create_mock_value_argument("objectValueFragment".to_owned(), "".to_owned());
        let mock_annotation = create_mock_resolver_annotation(vec![mock_argument]);
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation));
        let result = todo!("translate CallExpression at Kotlin line 182");
        assert!(todo!("translate PostfixExpression at Kotlin line 186").fragments.is_empty());
    }

    pub fn handles_both_object_value_fragment_and_query_value_fragment_together(&self) {
        let object_fragment = "fragment ObjectMain on User { id }".to_owned();
        let query_fragment = "fragment QueryMain on Query { user(id: \"1\") { id } }".to_owned();
        let mock_object_arg = create_mock_value_argument("objectValueFragment".to_owned(), object_fragment);
        let mock_query_arg = create_mock_value_argument("queryValueFragment".to_owned(), query_fragment);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_object_arg, mock_query_arg]);
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation), "User".to_owned());
        let result = todo!("translate CallExpression at Kotlin line 203");
        assert_eq!(2, todo!("translate PostfixExpression at Kotlin line 207").fragments.len());
        assert!(result.fragments.todo!("translate CallExpression at Kotlin line 208"));
        assert!(result.fragments.todo!("translate CallExpression at Kotlin line 209"));
    }

    fn create_mock_variables_nested_class(&self, types_strings: String) -> KSClassDeclaration {
        let mock_types_arg = todo!("translate CallExpression at Kotlin line 213");
        let mock_variables_annotation = todo!("translate CallExpression at Kotlin line 217");
        return todo!("translate CallExpression at Kotlin line 221");
    }

    pub fn resolver_with_zero_variables_classes_passes(&self) {
        let longhand_fragment = "fragment Main on User { id }".to_owned();
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), longhand_fragment);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg]);
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation), empty_sequence());
        let result = todo!("translate CallExpression at Kotlin line 238");
        assert!(todo!("translate PostfixExpression at Kotlin line 242").variables_provider_var_names.is_empty());
    }

    pub fn resolver_with_one_variables_class_extracts_variable_names(&self) {
        let longhand_fragment = "fragment Main on User { id }".to_owned();
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), longhand_fragment);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg]);
        let nested_variables_class = create_mock_variables_nested_class("viewerId: ID".to_owned(), "listingId: String!".to_owned());
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation), sequence_of(nested_variables_class));
        let result = todo!("translate CallExpression at Kotlin line 258");
        assert_eq!(set_of("viewerId".to_owned(), "listingId".to_owned()), todo!("translate PostfixExpression at Kotlin line 262").variables_provider_var_names);
    }

    pub fn resolver_with_two_variables_classes_throws(&self) {
        let longhand_fragment = "fragment Main on User { id }".to_owned();
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), longhand_fragment);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg]);
        let nested_variables_class1 = create_mock_variables_nested_class("viewerId: ID".to_owned());
        let nested_variables_class2 = create_mock_variables_nested_class("listingId: String!".to_owned());
        let mock_declaration = create_mock_class_declaration("com.example".to_owned(), "TestResolver".to_owned(), sequence_of(mock_annotation), sequence_of(nested_variables_class1, nested_variables_class2));
        todo!("translate CallExpression at Kotlin line 279");
    }
}

pub struct ResolverSelectionSetProcessorTest_Process {
    pub temp_dir: File,
}

impl ResolverSelectionSetProcessorTest_Process {
    pub fn new() -> Self {
        Self { temp_dir: todo!("derive property at Kotlin line 289") }
    }

    fn create_mock_ks_name(&self, value: String) -> Inferred { todo!("translate CallExpression at Kotlin line 293") }

    fn create_mock_value_argument(&self, arg_name: String, value: KotlinAny) -> Inferred { todo!("translate CallExpression at Kotlin line 300") }

    fn create_mock_resolver_annotation(&self, arguments: Vec<KSValueArgument>) -> Inferred { todo!("translate CallExpression at Kotlin line 306") }

    fn create_mock_class_declaration(&self, package_name: String, class_name: String, annotations: Vec<KSAnnotation>, type_name: String) -> KSClassDeclaration {
        let mock_type_name_arg = todo!("translate CallExpression at Kotlin line 317");
        let mock_resolver_for_annotation = todo!("translate CallExpression at Kotlin line 321");
        let mock_base_class = todo!("translate CallExpression at Kotlin line 325");
        let mock_type_ref = todo!("translate CallExpression at Kotlin line 328");
        return todo!("translate CallExpression at Kotlin line 333");
    }

    fn create_compilation_schema_file(&self, schema_sdl: String) -> File {
        let wrapper_content = CompilationSchemaWrapperKtUtils::create_compilation_schema_sdl_wrapper_kt(schema_sdl);
        return File::new(self.temp_dir, CompilationSchemaWrapperKtUtils::compilation_schema_wrapper_kt_file)::todo!("translate CallExpression at Kotlin line 345");
    }

    pub fn process_extracts_resolvers_and_generates_fragments_file_when_option_is_provided(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 352").trim_indent();
        let schema_file = create_compilation_schema_file(schema_sdl);
        let output_stream = ByteArrayOutputStream::new();
        let mock_environment = mockk();
        let mock_code_generator = mockk();
        let mock_logger = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 364");
        todo!("translate BinaryExpression at Kotlin line 365");
        todo!("translate BinaryExpression at Kotlin line 366");
        todo!("translate BinaryExpression at Kotlin line 367");
        let user_fragment = "fragment UserMain on User { id name }".to_owned();
        let mock_user_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), user_fragment);
        let mock_user_annotation = create_mock_resolver_annotation(vec![mock_user_fragment_arg]);
        let mock_user_class_declaration = create_mock_class_declaration("com.example.resolver1".to_owned(), "UserResolver".to_owned(), sequence_of(mock_user_annotation), "User".to_owned());
        let photo_fragment = "fragment PhotoMain on Photo { id url caption }".to_owned();
        let mock_photo_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), photo_fragment);
        let mock_photo_annotation = create_mock_resolver_annotation(vec![mock_photo_fragment_arg]);
        let mock_photo_class_declaration = create_mock_class_declaration("com.example.resolver2".to_owned(), "PhotoResolver".to_owned(), sequence_of(mock_photo_annotation), "Photo".to_owned());
        let mock_schema_ks_file = todo!("translate CallExpression at Kotlin line 389");
        let mock_user_resolver_ks_file = todo!("translate CallExpression at Kotlin line 394");
        let mock_photo_resolver_ks_file = todo!("translate CallExpression at Kotlin line 398");
        let mock_resolver = todo!("translate CallExpression at Kotlin line 402");
        let processor = ResolverSelectionSetProcessor::new(mock_environment);
        let result = processor.process(mock_resolver);
        assert_eq!(vec![], result);
        todo!("translate CallExpression at Kotlin line 410");
        todo!("translate CallExpression at Kotlin line 411");
        let generated_content = output_stream.to_string();
        assert!(generated_content.contains("\"packageName\":\"com.example.resolver1\"".to_owned()));
        assert!(generated_content.contains("\"className\":\"UserResolver\"".to_owned()));
        assert!(generated_content.contains("\"sourceFileName\":\"UserResolver.kt\"".to_owned()));
        assert!(generated_content.contains("\"typeName\":\"User\"".to_owned()));
        assert!(generated_content.contains("fragment UserMain on User".to_owned()));
        assert!(generated_content.contains("\"packageName\":\"com.example.resolver2\"".to_owned()));
        assert!(generated_content.contains("\"className\":\"PhotoResolver\"".to_owned()));
        assert!(generated_content.contains("\"sourceFileName\":\"PhotoResolver.kt\"".to_owned()));
        assert!(generated_content.contains("\"typeName\":\"Photo\"".to_owned()));
        assert!(generated_content.contains("fragment PhotoMain on Photo".to_owned()));
    }

    pub fn process_skips_file_generation_when_fragments_output_file_option_is_absent(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 432").trim_indent();
        let schema_file = create_compilation_schema_file(schema_sdl);
        let mock_environment = mockk();
        let mock_code_generator = mockk();
        let mock_logger = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 442");
        todo!("translate BinaryExpression at Kotlin line 443");
        todo!("translate BinaryExpression at Kotlin line 444");
        let user_fragment = "fragment UserMain on User { id name }".to_owned();
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), user_fragment);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg]);
        let mock_class_declaration = create_mock_class_declaration("com.example".to_owned(), "UserResolver".to_owned(), sequence_of(mock_annotation), "User".to_owned());
        let mock_schema_ks_file = todo!("translate CallExpression at Kotlin line 456");
        let mock_resolver_ks_file = todo!("translate CallExpression at Kotlin line 461");
        let mock_resolver = todo!("translate CallExpression at Kotlin line 465");
        let processor = ResolverSelectionSetProcessor::new(mock_environment);
        processor.process(mock_resolver);
        todo!("translate CallExpression at Kotlin line 472");
    }

    pub fn process_skips_file_generation_when_no_resolver_specs_found(&self) {
        let schema_sdl = "type Query { hello: String }".to_owned();
        let schema_file = create_compilation_schema_file(schema_sdl);
        let mock_environment = mockk();
        let mock_code_generator = mockk();
        let mock_logger = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 484");
        todo!("translate BinaryExpression at Kotlin line 485");
        todo!("translate BinaryExpression at Kotlin line 486");
        let mock_schema_ks_file = todo!("translate CallExpression at Kotlin line 488");
        let mock_resolver = todo!("translate CallExpression at Kotlin line 493");
        let processor = ResolverSelectionSetProcessor::new(mock_environment);
        processor.process(mock_resolver);
        todo!("translate CallExpression at Kotlin line 500");
    }

    pub fn process_throws_when_variable_validation_fails(&self) {
        let mock_environment = mockk();
        let mock_code_generator = mockk();
        let mock_logger = mockk(true);
        todo!("translate BinaryExpression at Kotlin line 509");
        todo!("translate BinaryExpression at Kotlin line 510");
        todo!("translate BinaryExpression at Kotlin line 511");
        let mock_var_annotation = todo!("translate CallExpression at Kotlin line 514");
        let mock_fragment_arg = create_mock_value_argument("objectValueFragment".to_owned(), "fragment Main on User { id }".to_owned());
        let mock_variables_arg = create_mock_value_argument("variables".to_owned(), vec![mock_var_annotation]);
        let mock_annotation = create_mock_resolver_annotation(vec![mock_fragment_arg, mock_variables_arg]);
        let mock_class_declaration = create_mock_class_declaration("com.example".to_owned(), "UserResolver".to_owned(), sequence_of(mock_annotation), "User".to_owned());
        let mock_resolver_ks_file = todo!("translate CallExpression at Kotlin line 544");
        let mock_resolver = todo!("translate CallExpression at Kotlin line 548");
        let processor = ResolverSelectionSetProcessor::new(mock_environment);
        let exception = todo!("translate CallExpression at Kotlin line 554");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 557") == true);
    }
}

pub struct ResolverSelectionSetProcessorTest_ParseVariableNamesFromTypes {

}

impl ResolverSelectionSetProcessorTest_ParseVariableNamesFromTypes {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_list_returns_empty_set(&self) {
        assert_eq!(HashSet::new(), parse_variable_names_from_types(vec![]));
    }

    pub fn blank_entries_are_filtered_out(&self) {
        assert_eq!(HashSet::new(), parse_variable_names_from_types(vec!["".to_owned(), " ".to_owned(), "\t".to_owned()]));
    }

    pub fn single_valid_entry(&self) {
        assert_eq!(set_of("foo".to_owned()), parse_variable_names_from_types(vec!["foo: Int".to_owned()]));
    }

    pub fn multiple_valid_entries(&self) {
        assert_eq!(set_of("foo".to_owned(), "bar".to_owned()), parse_variable_names_from_types(vec!["foo: Int".to_owned(), "bar: String!".to_owned()]));
    }

    pub fn whitespace_is_trimmed(&self) {
        assert_eq!(set_of("foo".to_owned()), parse_variable_names_from_types(vec!["  foo : Int  ".to_owned()]));
    }

    pub fn malformed_entry_with_no_colon_throws(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 593");
        assert!(todo!("translate PostfixExpression at Kotlin line 597").contains("Invalid @Variables entry".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 598").contains("expected format 'name: Type'".to_owned()));
    }

    pub fn malformed_entry_with_too_many_colons_throws(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 603");
        assert!(todo!("translate PostfixExpression at Kotlin line 606").contains("Invalid @Variables entry".to_owned()));
    }

    pub fn malformed_entry_with_empty_name_throws(&self) {
        let exception = todo!("translate CallExpression at Kotlin line 611");
        assert!(todo!("translate PostfixExpression at Kotlin line 614").contains("variable name is empty".to_owned()));
    }
}
