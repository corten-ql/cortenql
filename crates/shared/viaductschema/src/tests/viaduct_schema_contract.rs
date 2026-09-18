// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/test/ViaductSchemaContract.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 16
pub type NSE = NoSuchElementException;

// Kotlin line 18
pub trait ViaductSchemaContract {
    fn create_schema(&self, schema: String) -> ViaductSchema { make_schema(schema).todo!("translate CallExpression at Kotlin line 109") }
    fn make_schema(&self, schema: String) -> ViaductSchema;
    fn type_definitions_have_exact_input_and_output_roles(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent()).todo!("translate CallExpression at Kotlin line 133");
    }
    fn object_fields_preserve_concrete_object_ownership(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 160").trim_indent()).todo!("translate CallExpression at Kotlin line 166");
    }
    fn effective_default_funs_should_throw_on_fields_of_output_types(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 184").trim_indent()).todo!("translate CallExpression at Kotlin line 192");
    }
    fn effective_default_funs_should_throw_on_has_defaults_with_no_default(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 207").trim_indent()).todo!("translate CallExpression at Kotlin line 215");
    }
    fn effective_default_funs_shouldn_t_throw_on_has_defaults_not_from_output_types(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 230").trim_indent()).todo!("translate CallExpression at Kotlin line 239");
    }
    fn test_the_fields_getter_that_takes_a_path(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 262").trim_indent()).todo!("translate CallExpression at Kotlin line 276");
    }
    fn never_has_args_accounts_for_directly_declared_arguments_and_input_fields(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 290").trim_indent()).todo!("translate CallExpression at Kotlin line 295");
    }
    fn never_has_args_accounts_for_arguments_added_by_objects_and_interfaces(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 308").trim_indent()).todo!("translate CallExpression at Kotlin line 323");
    }
    fn never_has_args_includes_fields_and_implementations_declared_in_extensions(&self) {
        create_schema(todo!("translate StringTemplateExpression at Kotlin line 344").trim_indent()).todo!("translate CallExpression at Kotlin line 352");
    }
    fn is_override_is_computed_correctly(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 366").trim_indent()).todo!("translate CallExpression at Kotlin line 372");
    }
    fn descriptions_are_descriptive(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 397").trim_indent()).todo!("translate CallExpression at Kotlin line 405");
    }
    fn as_type_expr_works(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 424").trim_indent()).todo!("translate CallExpression at Kotlin line 442");
    }
    fn one_of_directive_application(&self) {
        todo!("translate NamedFunction at Kotlin line 502");
        mk_schema("input Input @oneOf { a: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 513");
        mk_schema(todo!("translate StringTemplateExpression at Kotlin line 519").trim_indent()).todo!("translate CallExpression at Kotlin line 523");
        mk_schema("input Input @oneOf { a: Input, value: Int }".to_owned()).todo!("translate CallExpression at Kotlin line 533");
    }
    fn test_extension_lists_are_properly_constructed(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 543").trim_indent()).todo!("translate CallExpression at Kotlin line 559");
    }
    fn test_applied_directives_returns_the_right_list_of_directive_names(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 596").trim_indent()).todo!("translate CallExpression at Kotlin line 640");
    }
    fn test_extension_applied_directives(&self) {
        todo!("translate NamedFunction at Kotlin line 687");
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 699").trim_indent()).todo!("translate CallExpression at Kotlin line 726");
    }
    fn test_root_referential_integrity(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 744").trim_indent()).todo!("translate CallExpression at Kotlin line 754");
    }
    fn test_null_roots_are_null(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 764").trim_indent()).todo!("translate CallExpression at Kotlin line 770");
    }
    fn applied_directives_on_directive_args_are_populated(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 779").trim_indent()).todo!("translate CallExpression at Kotlin line 784");
    }
    fn applied_directive_defs_returns_directive_definitions(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 802").trim_indent()).todo!("translate CallExpression at Kotlin line 818");
    }
    fn type_with_description_returns_description_content(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 856").trim_indent());
        assert_eq!("A documented type".to_owned(), todo!("translate PostfixExpression at Kotlin line 863").description);
    }
    fn type_without_description_returns_null(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 869").trim_indent());
        assert_null(todo!("translate PostfixExpression at Kotlin line 875").description);
    }
    fn field_with_description_returns_description_content(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 881").trim_indent());
        let field = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 888")).field("foo".to_owned());
        assert_eq!("A documented field".to_owned(), todo!("translate PostfixExpression at Kotlin line 889").description);
    }
    fn field_without_description_returns_null(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 895").trim_indent());
        let field = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 901")).field("foo".to_owned());
        assert_null(todo!("translate PostfixExpression at Kotlin line 902").description);
    }
    fn enum_value_with_description_returns_description_content(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 908").trim_indent());
        let enum_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 917");
        assert_eq!("Active status".to_owned(), todo!("translate PostfixExpression at Kotlin line 918").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 919").description);
    }
    fn multi_line_description_is_preserved(&self) {
        let schema = create_schema("\"\"\"".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 925").trim_indent() + "\"\"\"\n".to_owned() + todo!("translate StringTemplateExpression at Kotlin line 928").trim_indent());
        let desc = todo!("translate PostfixExpression at Kotlin line 934").description;
        assert_not_null(desc);
        assert!(todo!("translate PostfixExpression at Kotlin line 936").contains("First line".to_owned()));
        assert!(desc.contains("Second line".to_owned()));
    }
    fn test_containing_schema_referential_integrity(&self) {
        self.create_schema(todo!("translate StringTemplateExpression at Kotlin line 943").trim_indent()).todo!("translate CallExpression at Kotlin line 953");
    }
}

pub struct ViaductSchemaContract_Companion {

}

impl ViaductSchemaContract_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn with_type(&self, type_: String, block: Box<dyn Fn(TypeDef) -> ()>) -> Inferred { block(self.types[type_].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 56"))) }

    fn with_extensions(&self, type_: String, block: Box<dyn Fn(Vec<Extension<KotlinAny, KotlinAny>>) -> ()>) -> Inferred { block(todo!("translate SafeQualifiedExpression at Kotlin line 62").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 63"))) }

    fn with_field(&self, type_: String, field: String, block: Box<dyn Fn(Field) -> ()>) -> Inferred { block(todo!("translate PostfixExpression at Kotlin line 70")) }

    fn with_arg(&self, type_: String, field: String, arg: String, block: Box<dyn Fn(FieldArg) -> ()>) -> Inferred { block(todo!("translate PostfixExpression at Kotlin line 77")) }

    fn with_enum_value(&self, enum_: String, value: String, block: Box<dyn Fn(EnumValue) -> ()>) -> Inferred { block(todo!("translate PostfixExpression at Kotlin line 83")) }

    fn assert_to_sting_contains(&self, msg: String, def: Def, expected: String) {
        let actual = def.to_string();
        todo!("translate ForExpression at Kotlin line 91");
        assert!(actual.contains(def.name), format!("{}: {}", msg, actual));
    }
}
