// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/RawTypeExprTests.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::utils::unparse_wrappers;

// Kotlin line 10
pub struct RawTypeExprTests {
    test_schema: String,
    schema: Inferred,
}

impl RawTypeExprTests {
    pub fn new() -> Self {
        Self { test_schema: todo!("translate StringTemplateExpression at Kotlin line 11"), schema: gj_schema_raw_from_registry(read_types(self.test_schema)) }
    }

    fn tex(&self, f: String) -> String {
        let coords = f.split('.');
        let tname: String = coords[0];
        let fname: String = coords[1];
        let tdef = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 58");
        let ftype = todo!("translate PostfixExpression at Kotlin line 59").type_;
        return ftype.unparse_wrappers();
    }

    fn assert_that_wrapper(&self, f: String, g: String) -> Inferred { todo!("translate CallExpression at Kotlin line 75") }

    pub fn no_lists(&self) {
        assert_that_wrapper("T1.f1".to_owned(), "?".to_owned());
        assert_that_wrapper("T2.a0".to_owned(), "?".to_owned());
        assert_that_wrapper("T2.a1".to_owned(), "!".to_owned());
    }

    pub fn lists_depth1(&self) {
        assert_that_wrapper("T2.b0".to_owned(), "??".to_owned());
        assert_that_wrapper("T2.b1".to_owned(), "!?".to_owned());
        assert_that_wrapper("T2.b2".to_owned(), "?!".to_owned());
        assert_that_wrapper("T2.b3".to_owned(), "!!".to_owned());
    }

    pub fn lists_depth2(&self) {
        assert_that_wrapper("T2.c0".to_owned(), "???".to_owned());
        assert_that_wrapper("T2.c1".to_owned(), "!??".to_owned());
        assert_that_wrapper("T2.c2".to_owned(), "?!?".to_owned());
        assert_that_wrapper("T2.c3".to_owned(), "!!?".to_owned());
        assert_that_wrapper("T2.c4".to_owned(), "??!".to_owned());
        assert_that_wrapper("T2.c5".to_owned(), "!?!".to_owned());
        assert_that_wrapper("T2.c6".to_owned(), "?!!".to_owned());
        assert_that_wrapper("T2.c7".to_owned(), "!!!".to_owned());
    }

    pub fn lists_depth3(&self) {
        assert_that_wrapper("T2.d00".to_owned(), "????".to_owned());
        assert_that_wrapper("T2.d01".to_owned(), "!???".to_owned());
        assert_that_wrapper("T2.d02".to_owned(), "?!??".to_owned());
        assert_that_wrapper("T2.d03".to_owned(), "!!??".to_owned());
        assert_that_wrapper("T2.d04".to_owned(), "??!?".to_owned());
        assert_that_wrapper("T2.d05".to_owned(), "!?!?".to_owned());
        assert_that_wrapper("T2.d06".to_owned(), "?!!?".to_owned());
        assert_that_wrapper("T2.d07".to_owned(), "!!!?".to_owned());
        assert_that_wrapper("T2.d08".to_owned(), "???!".to_owned());
        assert_that_wrapper("T2.d09".to_owned(), "!??!".to_owned());
        assert_that_wrapper("T2.d10".to_owned(), "?!?!".to_owned());
        assert_that_wrapper("T2.d11".to_owned(), "!!?!".to_owned());
        assert_that_wrapper("T2.d12".to_owned(), "??!!".to_owned());
        assert_that_wrapper("T2.d13".to_owned(), "!?!!".to_owned());
        assert_that_wrapper("T2.d14".to_owned(), "?!!!".to_owned());
        assert_that_wrapper("T2.d15".to_owned(), "!!!!".to_owned());
    }

    fn field_type(&self, f: String) -> TypeExpr<KotlinAny> {
        let coords = f.split('.');
        let tname: String = coords[0];
        let fname: String = coords[1];
        let tdef = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 130");
        return todo!("translate PostfixExpression at Kotlin line 131").type_;
    }

    pub fn unwrap_list(&self) {
        todo!("translate BinaryExpression at Kotlin line 137");
        todo!("translate BinaryExpression at Kotlin line 138");
        todo!("translate BinaryExpression at Kotlin line 139");
        todo!("translate BinaryExpression at Kotlin line 142");
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
        todo!("translate BinaryExpression at Kotlin line 145");
        todo!("translate BinaryExpression at Kotlin line 148");
        todo!("translate BinaryExpression at Kotlin line 149");
        todo!("translate BinaryExpression at Kotlin line 150");
        todo!("translate BinaryExpression at Kotlin line 151");
        todo!("translate BinaryExpression at Kotlin line 152");
        todo!("translate BinaryExpression at Kotlin line 153");
        todo!("translate BinaryExpression at Kotlin line 154");
        todo!("translate BinaryExpression at Kotlin line 155");
        todo!("translate BinaryExpression at Kotlin line 158");
        todo!("translate BinaryExpression at Kotlin line 159");
        todo!("translate BinaryExpression at Kotlin line 160");
        todo!("translate BinaryExpression at Kotlin line 161");
        todo!("translate BinaryExpression at Kotlin line 162");
        todo!("translate BinaryExpression at Kotlin line 163");
        todo!("translate BinaryExpression at Kotlin line 164");
        todo!("translate BinaryExpression at Kotlin line 165");
        todo!("translate BinaryExpression at Kotlin line 166");
        todo!("translate BinaryExpression at Kotlin line 167");
        todo!("translate BinaryExpression at Kotlin line 168");
        todo!("translate BinaryExpression at Kotlin line 169");
        todo!("translate BinaryExpression at Kotlin line 170");
        todo!("translate BinaryExpression at Kotlin line 171");
        todo!("translate BinaryExpression at Kotlin line 172");
        todo!("translate BinaryExpression at Kotlin line 173");
    }
}
