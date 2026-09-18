// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/TypeExprTests.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::utils::parse_wrappers;
use crate::utils::unparse_wrappers;

// Kotlin line 13
pub struct TypeExprTests {
    test_schema: String,
    schema: Inferred,
}

impl TypeExprTests {
    pub fn new() -> Self {
        Self { test_schema: todo!("translate StringTemplateExpression at Kotlin line 14"), schema: gj_schema_from_registry(read_types(self.test_schema)) }
    }

    fn tex(&self, f: String) -> String { field(f).unparse_wrappers() }

    fn type_(&self, name: String) -> TypeExpr<KotlinAny> { todo!("translate PostfixExpression at Kotlin line 59").as_type_expr() }

    fn field(&self, f: String) -> TypeExpr<KotlinAny> {
        let coords = f.split('.');
        let tname: String = coords[0];
        let fname: String = coords[1];
        let tdef = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 65");
        return todo!("translate PostfixExpression at Kotlin line 66").type_;
    }

    fn assert_that_wrapper(&self, f: String, g: String) -> Inferred { todo!("translate CallExpression at Kotlin line 81") }

    fn assert_nullable_at_depth(&self, expected: bool) {
        todo!("translate CallExpression at Kotlin line 90");
        expected.todo!("translate CallExpression at Kotlin line 91");
        todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn nullable_at_depth(&self) {
        type_("T2".to_owned()).assert_nullable_at_depth(true);
        field("T2.a0".to_owned()).assert_nullable_at_depth(true);
        field("T2.a1".to_owned()).assert_nullable_at_depth(false);
        field("T2.b0".to_owned()).assert_nullable_at_depth(true, true);
        field("T2.b1".to_owned()).assert_nullable_at_depth(false, true);
        field("T2.b2".to_owned()).assert_nullable_at_depth(true, false);
        field("T2.b3".to_owned()).assert_nullable_at_depth(false, false);
        field("T2.c0".to_owned()).assert_nullable_at_depth(true, true, true);
        field("T2.c1".to_owned()).assert_nullable_at_depth(false, true, true);
        field("T2.c2".to_owned()).assert_nullable_at_depth(true, false, true);
        field("T2.c3".to_owned()).assert_nullable_at_depth(false, false, true);
        field("T2.c4".to_owned()).assert_nullable_at_depth(true, true, false);
        field("T2.c5".to_owned()).assert_nullable_at_depth(false, true, false);
        field("T2.c6".to_owned()).assert_nullable_at_depth(true, false, false);
        field("T2.c7".to_owned()).assert_nullable_at_depth(false, false, false);
        field("T2.d00".to_owned()).assert_nullable_at_depth(true, true, true, true);
        field("T2.d01".to_owned()).assert_nullable_at_depth(false, true, true, true);
        field("T2.d02".to_owned()).assert_nullable_at_depth(true, false, true, true);
        field("T2.d03".to_owned()).assert_nullable_at_depth(false, false, true, true);
        field("T2.d04".to_owned()).assert_nullable_at_depth(true, true, false, true);
        field("T2.d05".to_owned()).assert_nullable_at_depth(false, true, false, true);
        field("T2.d06".to_owned()).assert_nullable_at_depth(true, false, false, true);
        field("T2.d07".to_owned()).assert_nullable_at_depth(false, false, false, true);
        field("T2.d08".to_owned()).assert_nullable_at_depth(true, true, true, false);
        field("T2.d09".to_owned()).assert_nullable_at_depth(false, true, true, false);
        field("T2.d10".to_owned()).assert_nullable_at_depth(true, false, true, false);
        field("T2.d11".to_owned()).assert_nullable_at_depth(false, false, true, false);
        field("T2.d12".to_owned()).assert_nullable_at_depth(true, true, false, false);
        field("T2.d13".to_owned()).assert_nullable_at_depth(false, true, false, false);
        field("T2.d14".to_owned()).assert_nullable_at_depth(true, false, false, false);
        field("T2.d15".to_owned()).assert_nullable_at_depth(false, false, false, false);
    }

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

    pub fn parse_wrapper_error_cases(&self) {
        todo!("translate CallExpression at Kotlin line 193");
        todo!("translate CallExpression at Kotlin line 194");
        todo!("translate CallExpression at Kotlin line 195");
        todo!("translate CallExpression at Kotlin line 196");
        todo!("translate CallExpression at Kotlin line 197");
    }

    pub fn unwrap_list(&self) {
        todo!("translate BinaryExpression at Kotlin line 203");
        todo!("translate BinaryExpression at Kotlin line 204");
        todo!("translate BinaryExpression at Kotlin line 205");
        todo!("translate BinaryExpression at Kotlin line 208");
        todo!("translate BinaryExpression at Kotlin line 209");
        todo!("translate BinaryExpression at Kotlin line 210");
        todo!("translate BinaryExpression at Kotlin line 211");
        todo!("translate BinaryExpression at Kotlin line 214");
        todo!("translate BinaryExpression at Kotlin line 215");
        todo!("translate BinaryExpression at Kotlin line 216");
        todo!("translate BinaryExpression at Kotlin line 217");
        todo!("translate BinaryExpression at Kotlin line 218");
        todo!("translate BinaryExpression at Kotlin line 219");
        todo!("translate BinaryExpression at Kotlin line 220");
        todo!("translate BinaryExpression at Kotlin line 221");
        todo!("translate BinaryExpression at Kotlin line 224");
        todo!("translate BinaryExpression at Kotlin line 225");
        todo!("translate BinaryExpression at Kotlin line 226");
        todo!("translate BinaryExpression at Kotlin line 227");
        todo!("translate BinaryExpression at Kotlin line 228");
        todo!("translate BinaryExpression at Kotlin line 229");
        todo!("translate BinaryExpression at Kotlin line 230");
        todo!("translate BinaryExpression at Kotlin line 231");
        todo!("translate BinaryExpression at Kotlin line 232");
        todo!("translate BinaryExpression at Kotlin line 233");
        todo!("translate BinaryExpression at Kotlin line 234");
        todo!("translate BinaryExpression at Kotlin line 235");
        todo!("translate BinaryExpression at Kotlin line 236");
        todo!("translate BinaryExpression at Kotlin line 237");
        todo!("translate BinaryExpression at Kotlin line 238");
        todo!("translate BinaryExpression at Kotlin line 239");
    }
}
