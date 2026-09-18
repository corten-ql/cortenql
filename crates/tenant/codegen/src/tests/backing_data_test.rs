// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/BackingDataTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::tests::utils::expr;
use crate::tests::utils::field;
use crate::tests::utils::typedef;

// Kotlin line 13
pub struct BackingDataTest {

}

impl BackingDataTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn mk_schema(&self, sdl: String) -> ViaductSchema { viaduct.graphql.schema.test.create_schema(todo!("translate StringTemplateExpression at Kotlin line 16").trim_indent()) }

    pub fn type_def_is_backing_data_type(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 26").trim_indent());
        assert!(schema.typedef("BackingData".to_owned()).is_backing_data_type);
        assert_false(schema.typedef("Obj".to_owned()).is_backing_data_type);
        assert_false(schema.expr("Obj".to_owned(), "f1".to_owned()).base_type_def.is_backing_data_type);
        assert!(schema.expr("Obj".to_owned(), "f2".to_owned()).base_type_def.is_backing_data_type);
    }

    pub fn field_is_backing_data_type(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 42").trim_indent());
        assert_false(schema.field("Obj".to_owned(), "f1".to_owned()).is_backing_data_type);
        assert!(schema.field("Obj".to_owned(), "f2".to_owned()).is_backing_data_type);
        assert!(schema.field("Obj".to_owned(), "f3".to_owned()).is_backing_data_type);
    }

    pub fn directive_backing_data(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent());
        assert_eq!(BackingData::new("Cls".to_owned()), schema.field("Obj".to_owned(), "f1".to_owned()).applied_directives.backing_data);
    }

    pub fn record_codegen_included_fields(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 70").trim_indent());
        assert_eq!(vec![schema.field("Obj".to_owned(), "f2".to_owned())], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 85")).codegen_included_fields);
        assert_eq!(vec![schema.field("Interface".to_owned(), "f2".to_owned())], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 86")).codegen_included_fields);
        assert_eq!(vec![schema.field("Input".to_owned(), "f2".to_owned())], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 87")).codegen_included_fields);
    }

    pub fn kotlin_type_string(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 93").trim_indent());
        schema.field("Obj".to_owned(), "f1".to_owned()).assert_kotlin_type_string("kotlin.Any?".to_owned());
        schema.field("Obj".to_owned(), "f2".to_owned()).assert_kotlin_type_string("kotlin.Any".to_owned());
        schema.field("Obj".to_owned(), "f3".to_owned()).assert_kotlin_type_string("kotlin.collections.List<kotlin.Any?>?".to_owned());
        schema.field("Obj".to_owned(), "f4".to_owned()).assert_kotlin_type_string("kotlin.collections.List<kotlin.Any>".to_owned());
    }
}
