// Draft only. Source core/tenant/runtime/src/testFixtures/kotlin/viaduct/tenant/runtime/execution/subqueryexecution/SubqueryExecutionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::tests::test_schema::TestSchema;
use crate::tests::kotlin_feature_app_test_contract_base::KotlinFeatureAppTestContractBase;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 15
pub struct SubqueryExecutionContractTest {

}

impl SubqueryExecutionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unbatched_field_and_node_resolvers_recover_a_subquery_failure(&self, runtime2: bool) {
        select_engine(runtime2);
        let node_id = GlobalIDCodecDefault::serialize("SubqueryNode".to_owned(), SubqueryExecutionFixtures::recover);
        execute(todo!("translate StringTemplateExpression at Kotlin line 145")).todo!("translate CallExpression at Kotlin line 152");
    }

    pub fn a_resolver_recovers_when_runtime2_rejects_a_non_null_subquery_variable_that_was_not_supplied(&self) {
        select_engine(true);
        execute("{ recoverUnboundSubquery }".to_owned()).todo!("translate CallExpression at Kotlin line 164");
    }

    pub fn ctx_query_uses_the_argument_default_for_a_variable_that_was_not_supplied(&self, runtime2: bool) {
        select_engine(runtime2);
        execute("{ greetWithoutName }".to_owned()).todo!("translate CallExpression at Kotlin line 173");
    }

    pub fn an_outer_mutation_resolver_recovers_when_the_inner_resolver_fails(&self, runtime2: bool) {
        select_engine(runtime2);
        execute("mutation { recoverSubmutation }".to_owned()).todo!("translate CallExpression at Kotlin line 182");
    }

    pub fn batched_field_subqueries_preserve_successful_and_recovered_items(&self, runtime2: bool) {
        select_engine(runtime2);
        let result = execute("{ subqueryItems { value } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 195")), result.get_data());
        assert_eq!(vec!["subqueryItems".to_owned(), 2, "value".to_owned()], result.errors.single().path);
    }

    pub fn batched_node_subqueries_preserve_successful_and_recovered_items(&self, runtime2: bool) {
        select_engine(runtime2);
        let ids = SubqueryExecutionFixtures::batch_modes::todo!("translate CallExpression at Kotlin line 210");
        let result = execute(format!("query(\{}: [ID!]!) { nodes(ids: \{}) { ... on BatchedSubqueryNode { value } } }", ids, ids), map_of(todo!("translate BinaryExpression at Kotlin line 213")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 217")), result.get_data());
        assert_eq!(1, result.errors.len());
    }

    fn select_engine(&self, runtime2: bool) {
        todo!("translate CallExpression at Kotlin line 224");
    }

    pub fn reset_counter(&self) {

    }

    pub fn ctx_query_executes_subquery_against_query_root(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 240").trim_indent()).todo!("translate CallExpression at Kotlin line 247");
    }

    pub fn ctx_query_accesses_multiple_query_fields(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 259").trim_indent()).todo!("translate CallExpression at Kotlin line 266");
    }

    pub fn ctx_query_with_field_arguments(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 278").trim_indent()).todo!("translate CallExpression at Kotlin line 285");
    }

    pub fn ctx_mutation_executes_nested_mutation_subquery_from_mutation_resolver(&self) {
        reset_counter();
        execute(todo!("translate StringTemplateExpression at Kotlin line 298").trim_indent()).todo!("translate CallExpression at Kotlin line 303");
        execute(todo!("translate StringTemplateExpression at Kotlin line 310").trim_indent()).todo!("translate CallExpression at Kotlin line 315");
    }

    pub fn mutation_resolver_uses_ctx_query_to_fetch_query_data(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 325").trim_indent()).todo!("translate CallExpression at Kotlin line 330");
    }

    pub fn query_selections_provides_alternative_to_ctx_query_for_simple_cases(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 340").trim_indent()).todo!("translate CallExpression at Kotlin line 348");
    }

    pub fn nested_subquery_execution(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 361").trim_indent()).todo!("translate CallExpression at Kotlin line 370");
    }

    pub fn ctx_query_with_nested_object_dereferences_nested_getters(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 384").trim_indent()).todo!("translate CallExpression at Kotlin line 391");
    }

    pub fn ctx_query_with_variables_map(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 403").trim_indent()).todo!("translate CallExpression at Kotlin line 410");
    }

    pub fn ctx_mutation_result_combined_with_argument(&self) {
        reset_counter();
        execute(todo!("translate StringTemplateExpression at Kotlin line 424").trim_indent()).todo!("translate CallExpression at Kotlin line 429");
    }

    pub fn ctx_query_with_variables_map_from_mutation_context(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 440").trim_indent()).todo!("translate CallExpression at Kotlin line 445");
    }
}

// Kotlin line 454
pub struct SubqueryExecutionFixtures {
    pub recover: String,
    success: String,
    pub batch_modes: Inferred,
    pub failing_mutation_variables: HashMap<String, KotlinAny>,
}

impl SubqueryExecutionFixtures {
    pub fn new() -> Self {
        Self { recover: "recover".to_owned(), success: "success".to_owned(), batch_modes: vec![self.success, self.recover, "fail".to_owned()], failing_mutation_variables: map_of(todo!("translate BinaryExpression at Kotlin line 462")) }
    }

    pub fn query_variables(&self, mode: String, unsupported_variable: KotlinAny) -> HashMap<String, KotlinAny> { map_of(todo!("translate BinaryExpression at Kotlin line 468")) }

    pub fn query_value(&self, mode: String, value: Option<i32>, failure: Option<KotlinError>) -> String {
        if failure == None { return value.to_string() };
        if mode == self.recover && todo!("translate IsExpression at Kotlin line 477") { return "recovered".to_owned() };
        todo!("map exception to Result at Kotlin line 478");
    }

    pub fn batch_item_failure(&self, failure: KotlinError) -> KotlinError { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 482").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 482")) }

    pub fn field_batch_value(&self, value: String, batch_size: i32) -> String { format!("{} from {} items", value, batch_size) }

    pub fn node_batch_value(&self, value: String, batch_size: i32) -> String { format!("{} from {} nodes", value, batch_size) }

    pub fn validate_mutation_multiplier(&self, multiplier: i32) {
        if multiplier < 0 { todo!("map exception to Result at Kotlin line 498") };
    }

    pub fn recover_unbound_variable(&self, failure: Option<KotlinError>) -> String {
        todo!("translate CallExpression at Kotlin line 503");
        let rejected_by_engine = todo!("translate CallExpression at Kotlin line 504").todo!("translate CallExpression at Kotlin line 504");
        if !rejected_by_engine { todo!("map exception to Result at Kotlin line 508") };
        return "recovered".to_owned();
    }

    pub fn recover_mutation_failure(&self, failure: Option<KotlinError>) -> String {
        todo!("translate CallExpression at Kotlin line 514");
        let nested_failure = todo!("translate CallExpression at Kotlin line 515").filter_is_instance().first_or_null().unwrap_or_else(|| todo!("map exception to Result at Kotlin line 516"));
        return todo!("translate StringTemplateExpression at Kotlin line 517");
    }

    fn unwrap_completion_failure(&self) -> KotlinError { todo!("translate CallExpression at Kotlin line 520").last() }
}

pub struct SubqueryExecutionFixtures_NestedMutationFailure {
    pub multiplier: i32,
}

impl SubqueryExecutionFixtures_NestedMutationFailure {
    pub fn new(multiplier: i32) -> Self {
        Self { multiplier }
    }
}
