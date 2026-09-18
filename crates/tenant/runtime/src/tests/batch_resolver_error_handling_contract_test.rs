// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/batchresolver/errorhandling/BatchResolverErrorHandlingContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 8
pub struct BatchResolverErrorHandlingContractTest {
    pub internal_id_to_omit: Option<String>,
}

impl BatchResolverErrorHandlingContractTest {
    pub fn new() -> Self {
        Self { internal_id_to_omit: None }
    }

    fn foo_global_id(&self, internal_id: String) -> Inferred { GlobalIDCodecDefault::serialize("Foo".to_owned(), internal_id) }

    pub fn batch_resolver_omission_fails_the_entire_invocation(&self) {
        self.internal_id_to_omit = "1".to_owned();
        let id1 = foo_global_id("1".to_owned());
        let id2 = foo_global_id("2".to_owned());
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 36").trim_indent());
        assert(result.errors.len() == 2);
        assert(result.errors.todo!("translate CallExpression at Kotlin line 54"));
        assert(result.errors.todo!("translate CallExpression at Kotlin line 59").to_set() == set_of(vec!["f1".to_owned()], vec!["f2".to_owned()]));
        assert(result.errors.todo!("translate CallExpression at Kotlin line 60"));
        let data = todo!("translate PostfixExpression at Kotlin line 62");
        assert(data["f1".to_owned()] == None);
        assert(data["f2".to_owned()] == None);
    }

    pub fn batch_resolver_contexts_contain_correct_client_selections(&self) {
        self.internal_id_to_omit = None;
        let id1 = foo_global_id("1".to_owned());
        let id2 = foo_global_id("2".to_owned());
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 75").trim_indent());
        todo!("translate CallExpression at Kotlin line 91");
        let data = todo!("translate PostfixExpression at Kotlin line 93");
        let f1_data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 94");
        let f2_data = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 95");
        let f1_selections = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 96");
        let f2_selections = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 97");
        todo!("translate CallExpression at Kotlin line 99");
        todo!("translate CallExpression at Kotlin line 102");
        todo!("translate CallExpression at Kotlin line 106");
    }
}
