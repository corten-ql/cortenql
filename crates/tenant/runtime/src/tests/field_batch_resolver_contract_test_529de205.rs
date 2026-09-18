// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/fieldbatch/FieldBatchResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;

// Kotlin line 10
pub struct FieldBatchResolverContractTest {

}

impl FieldBatchResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn batch_item_errors_preserve_successful_and_null_siblings(&self) {
        let result = execute("{ items(count: 3) { id outcomeField } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 45")), result.get_data());
        assert_eq!(1, result.errors.len());
        assert_eq!(vec!["items".to_owned(), 2, "outcomeField".to_owned()], result.errors.single().path);
        assert!(result.errors.single().message.contains("item failed".to_owned()));
    }

    pub fn batch_invocation_failure_reports_every_affected_field(&self) {
        let result = execute("{ items(count: 2) { id outcomeField(failBatch: true) } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 64")), result.get_data());
        assert_eq!(2, result.errors.len());
        assert_eq!(set_of(vec!["items".to_owned(), 0, "outcomeField".to_owned()], vec!["items".to_owned(), 1, "outcomeField".to_owned()]), result.errors.todo!("translate CallExpression at Kotlin line 72").to_set());
        assert!(result.errors.todo!("translate CallExpression at Kotlin line 73"));
    }

    pub fn field_batch_resolver_batches_multiple_field_requests(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 79").trim_indent()).todo!("translate CallExpression at Kotlin line 87");
    }

    pub fn field_batch_resolver_works_with_single_item(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 110").trim_indent()).todo!("translate CallExpression at Kotlin line 118");
    }

    pub fn field_batch_resolver_returns_list_of_eod(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 133").trim_indent()).todo!("translate CallExpression at Kotlin line 143");
    }
}
