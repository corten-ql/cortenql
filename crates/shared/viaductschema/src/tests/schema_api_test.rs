// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/SchemaApiTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 16
pub struct SchemaApiTest {

}

impl SchemaApiTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn enum_value_lookup_by_name(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 31");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let enum_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 40");
        let active_value = enum_type.value("ACTIVE".to_owned());
        assert_not_null(active_value);
        assert_eq!("ACTIVE".to_owned(), todo!("translate PostfixExpression at Kotlin line 43").name);
        assert_null(enum_type.value("NONEXISTENT".to_owned()));
    }

    pub fn enum_value_returns_null_for_non_existent_values(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 49").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 54");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let enum_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 63");
        assert_null(enum_type.value("YELLOW".to_owned()));
        assert_null(enum_type.value("".to_owned()));
        assert_null(enum_type.value("red".to_owned()));
    }

    pub fn field_lookup_by_name(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 71").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 78");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 87");
        let field1 = query_type.field("field1".to_owned());
        assert_not_null(field1);
        assert_eq!("field1".to_owned(), todo!("translate PostfixExpression at Kotlin line 90").name);
        assert_null(query_type.field("nonexistent".to_owned()));
    }

    pub fn field_lookup_returns_null_for_non_existent_fields(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 96").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 104");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 113");
        assert_null(user_type.field("email".to_owned()));
        assert_null(user_type.field("".to_owned()));
    }

    pub fn to_string_methods_produce_valid_output(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 120").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 127");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let enum_type = todo!("translate PostfixExpression at Kotlin line 136");
        assert(enum_type.to_string().contains("Status".to_owned()));
        let union_type = todo!("translate PostfixExpression at Kotlin line 139");
        assert(union_type.to_string().contains("Pet".to_owned()));
        let interface_type = todo!("translate PostfixExpression at Kotlin line 142");
        assert(interface_type.to_string().contains("Node".to_owned()));
        let object_type = todo!("translate PostfixExpression at Kotlin line 145");
        assert(object_type.to_string().contains("Query".to_owned()));
    }

    pub fn enum_value_to_string_produces_valid_output(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 151").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 156");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let enum_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 165");
        let active_value = todo!("translate PostfixExpression at Kotlin line 166");
        assert(active_value.to_string().contains("ACTIVE".to_owned()));
    }

    pub fn field_to_string_produces_valid_output(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 172").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 178");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 187");
        let field = todo!("translate PostfixExpression at Kotlin line 188");
        assert(field.to_string().contains("user".to_owned()));
    }

    pub fn directive_to_string_produces_valid_output(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 194").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 202");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let directive = todo!("translate PostfixExpression at Kotlin line 211");
        assert(directive.to_string().contains("deprecated".to_owned()));
    }

    pub fn field_lookup_by_path_with_single_element(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 217").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 225");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 234");
        let field = user_type.field(vec!["name".to_owned()]);
        assert_not_null(field);
        assert_eq!("name".to_owned(), field.name);
    }

    pub fn field_lookup_by_path_with_nested_fields(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 242").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 254");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 263");
        let field = user_type.field(vec!["address".to_owned(), "street".to_owned()]);
        assert_not_null(field);
        assert_eq!("street".to_owned(), field.name);
    }

    pub fn field_lookup_by_path_throws_exception_for_non_existent_path(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 271").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 282");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 291");
        todo!("translate CallExpression at Kotlin line 292");
        todo!("translate CallExpression at Kotlin line 295");
    }

    pub fn field_lookup_by_empty_path_throws_exception(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 302").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 308");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 317");
        todo!("translate CallExpression at Kotlin line 318");
    }

    pub fn access_root_operation_type_definitions(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 325").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 339");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        assert_not_null(bschema.query_type_def);
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 350"));
        assert_not_null(bschema.mutation_type_def);
        assert_eq!("Mutation".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 354"));
        assert_not_null(bschema.subscription_type_def);
        assert_eq!("Subscription".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 358"));
    }

    pub fn root_operation_type_definitions_return_null_when_not_present(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 363").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 369");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bschema = ViaductSchema::from_binary_file(ByteArrayInputStream::new(tmp.to_byte_array()));
        assert_not_null(bschema.query_type_def);
        assert_null(bschema.mutation_type_def);
        assert_null(bschema.subscription_type_def);
    }

    pub fn read_descriptions_false_skips_descriptions_and_returns_null(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 385").trim_indent();
        let schema = todo!("translate CallExpression at Kotlin line 398");
        let tmp = ByteArrayOutputStream::new();
        schema.to_binary_file(tmp);
        let bytes = tmp.to_byte_array();
        let no_desc = ViaductSchema::from_binary_file(ByteArrayInputStream::new(bytes));
        assert_null(todo!("translate PostfixExpression at Kotlin line 409").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 410").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 411").description);
        let with_desc = ViaductSchema::from_binary_file(ByteArrayInputStream::new(bytes), true);
        assert_eq!("A documented type".to_owned(), todo!("translate PostfixExpression at Kotlin line 415").description);
        assert_eq!("A documented field".to_owned(), todo!("translate PostfixExpression at Kotlin line 416").description);
        assert_eq!("Active status".to_owned(), todo!("translate PostfixExpression at Kotlin line 417").description);
        assert_null(todo!("translate PostfixExpression at Kotlin line 418").description);
    }
}
