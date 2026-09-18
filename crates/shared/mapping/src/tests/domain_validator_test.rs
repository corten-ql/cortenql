// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/DomainValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::tests::mocks::MockSchema;
use crate::tests::domain_validator::DomainValidator;
use crate::tests::domain_validator::RoundtripError;
use crate::tests::domain_validator::ValueRoundtripError;

// Kotlin line 22
pub struct DomainValidatorTest {
    cfg: Inferred,
}

impl DomainValidatorTest {
    pub fn new() -> Self {
        Self { cfg: Config::default + (todo!("translate BinaryExpression at Kotlin line 23")) }
    }

    pub fn check_all_with_schema_passes_for_valid_domain(&self) { todo!("translate CallExpression at Kotlin line 27") }

    pub fn check_all_with_schema_throws_value_roundtrip_error_with_seed_for_invalid_domain(&self) { todo!("translate CallExpression at Kotlin line 35") }

    pub fn check_all_with_schema_throws_roundtrip_error_with_seed_when_domain_throws(&self) { todo!("translate CallExpression at Kotlin line 59") }

    pub fn check_all_fails_for_non_bijective_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn check_all_passes_for_ir_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn check_all_passes_for_simple_test_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        todo!("translate CallExpression at Kotlin line 107");
    }

    pub fn check_all_round_trips_objects_and_input_objects(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 115").trim_indent())::schema;
        let mapped_forward = HashSet::new();
        let inverted = HashSet::new();
        let domain = todo!("translate ObjectLiteralExpression at Kotlin line 122");
        let validator = DomainValidator::new(domain, schema, random_source);
        todo!("translate CallExpression at Kotlin line 130");
        assert_eq!(set_of("Inp".to_owned(), "Query".to_owned(), "PageInfo".to_owned()), mapped_forward.to_set());
        assert_eq!(set_of("Inp".to_owned(), "Query".to_owned(), "PageInfo".to_owned()), inverted.to_set());
    }

    pub fn check_throws_value_roundtrip_error_for_non_bijective_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        let err = todo!("translate CallExpression at Kotlin line 141");
        assert_null(err.seed);
    }

    pub fn check_throws_roundtrip_error_for_throwing_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        let cause = RuntimeException::new();
        let err = todo!("translate CallExpression at Kotlin line 152");
        assert_null(err.seed);
        assert_same(cause, err.cause);
    }

    pub fn check_does_not_throw_for_valid_domain(&self) {
        let schema = "type Query { x:Int }".to_owned().as_schema;
        todo!("translate CallExpression at Kotlin line 163");
    }

    pub fn create_with_custom_generator(&self) {
        let obj = IR::value::Object::new("Query".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 171")));
        let domain = todo!("translate ObjectLiteralExpression at Kotlin line 172");
        let validator = DomainValidator::new(domain, Arb::constant(obj), random_source);
        todo!("translate CallExpression at Kotlin line 181");
    }
}

// Kotlin line 187
pub struct NonBijectiveTestDomain {
    pub conv: Inferred,
}

impl NonBijectiveTestDomain {
    pub fn new() -> Self {
        Self { conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 189"), todo!("translate LambdaExpression at Kotlin line 190")) }
    }
}

// Kotlin line 194
pub struct ThrowingTestDomain {
    pub cause: KotlinError,
    pub conv: Inferred,
}

impl ThrowingTestDomain {
    pub fn new(cause: KotlinError) -> Self {
        Self { cause, conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 198"), todo!("translate LambdaExpression at Kotlin line 199")) }
    }
}

// Kotlin line 203
pub struct IdentityDomain {
    pub conv: Inferred,
}

impl IdentityDomain {
    pub fn new() -> Self {
        Self { conv: Conv::identity() }
    }
}
