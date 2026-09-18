// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/KmUtilsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::km_utils::km_list_of_type;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_codegen::common_utils::name;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::tests::with_schema::with_schema;

// Kotlin line 22
pub struct KmUtilsTest {
    pub pkg_name: String,
    pub pkg: Inferred,
}

impl KmUtilsTest {
    pub fn new() -> Self {
        Self { pkg_name: "testing".to_owned(), pkg: KmName::new("testing".to_owned()) }
    }

    pub fn test_list_km_type(&self) {
        todo!("translate CallExpression at Kotlin line 28");
    }

    pub fn test_list_input_km_type_variance(&self) {
        todo!("translate CallExpression at Kotlin line 75");
    }

    pub fn test_list_input_km_type_v2_variance(&self) {
        todo!("translate CallExpression at Kotlin line 141");
    }

    pub fn test_paged_connection_km_type(&self) {
        todo!("translate CallExpression at Kotlin line 207");
    }

    fn assert_km_type_equals(&self, expected: Option<KmType>, actual: Option<KmType>) {
        if expected == None {
            assert_null(actual);
            return;
        };
        assert_eq!(expected.is_nullable, todo!("translate PostfixExpression at Kotlin line 249").is_nullable);
        assert_eq!((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 251")).name, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 252")).name);
        todo!("translate ForExpression at Kotlin line 254");
    }

    pub fn test_connection_km_type_v2(&self) {
        todo!("translate CallExpression at Kotlin line 264");
    }

    pub fn test_value_in_ct_syntax(&self) {
        todo!("translate CallExpression at Kotlin line 295");
    }
}
