// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/ExecutorValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::tests::mocks::MockCheckerExecutor;
use vd_engine_api::tests::mocks::MockCheckerExecutorFactory;
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockNodeBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use vd_engine_api::tests::mocks::MockTenantModuleBootstrapper;
use vd_engine_api::tests::mocks::to_dispatcher_registry_factory;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;
use crate::validator::Validator;

// Kotlin line 21
pub struct ExecutorValidatorTest {
    module_bootstrap: Inferred,
}

impl ExecutorValidatorTest {
    pub fn new() -> Self {
        Self { module_bootstrap: MockTenantModuleBootstrapper::new(vec![todo!("translate BinaryExpression at Kotlin line 24")], vec![todo!("translate BinaryExpression at Kotlin line 30")], MockSchema::minimal) }
    }

    fn test(&self, modules: Vec<MockTenantModuleBootstrapper>, checker_executor_factory: CheckerExecutorFactory, node_resolver_validator: Validator<NodeResolverExecutorValidationCtx>, resolver_executor_validator: Validator<FieldResolverExecutorValidationCtx>, required_selection_set_validator: Validator<RequiredSelectionsValidationCtx>, checker_executor_validator: Validator<CheckerExecutorValidationCtx>) {
        let validator = ExecutorValidator::new(node_resolver_validator, resolver_executor_validator, required_selection_set_validator, checker_executor_validator);
        modules.to_dispatcher_registry_factory(validator, checker_executor_factory).create(MockSchema::mk("type Foo implements Node { id: ID! field: Int }".to_owned()));
    }

    pub fn passes_on_validator_success(&self) {
        todo!("translate CallExpression at Kotlin line 50");
    }

    pub fn default_set_rejects_defer_in_required_selection_sets(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 58").trim_indent());
        let bootstrap = MockTenantModuleBootstrapper::new(vec![todo!("translate BinaryExpression at Kotlin line 66")], schema);
        let error = todo!("translate CallExpression at Kotlin line 74");
        assert!(todo!("translate PostfixExpression at Kotlin line 79").contains("@defer".to_owned()), error.message);
        assert!(todo!("translate PostfixExpression at Kotlin line 80").contains("Foo.field".to_owned()), error.message);
    }

    pub fn default_set_rejects_selective_resolver_on_a_mutation_namespace_field(&self) {
        let mutation_schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 86").trim_indent());
        let bootstrap = MockTenantModuleBootstrapper::new(vec![todo!("translate BinaryExpression at Kotlin line 94")], mutation_schema);
        todo!("translate CallExpression at Kotlin line 101");
    }

    pub fn default_set_rejects_parent_in_a_checker_selection_set(&self, field_checker: bool) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 111").trim_indent());
        let checker = MockCheckerExecutor::new(map_of(todo!("translate BinaryExpression at Kotlin line 117")));
        let checker_executor_factory = if field_checker {
            MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 119")), None);
        } else {
            MockCheckerExecutorFactory::new(None, map_of(todo!("translate BinaryExpression at Kotlin line 121")));
        };
        let exception = todo!("translate CallExpression at Kotlin line 123");
        let expected_checker = if field_checker { "Field checker for User.id".to_owned() } else { "Type checker for User".to_owned() };
        assert!(todo!("translate PostfixExpression at Kotlin line 128").contains(format!("{} selects @parent fields (rss: [User.parent])", expected_checker)), exception.message);
    }

    pub fn default_set_rejects_a_field_checker_registered_on_a_parent_field(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 134").trim_indent());
        let checker_executor_factory = MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 140")), None);
        let exception = todo!("translate CallExpression at Kotlin line 141");
        assert!(todo!("translate PostfixExpression at Kotlin line 145").contains("Field checker for User.parent is registered on a @parent field".to_owned()), exception.message);
    }

    pub fn default_set_accepts_a_checker_on_a_type_with_a_parent_field(&self, field_checker: bool) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 152").trim_indent());
        let checker_executor_factory = if field_checker {
            MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 159")), None);
        } else {
            MockCheckerExecutorFactory::new(None, map_of(todo!("translate BinaryExpression at Kotlin line 161")));
        };
        todo!("translate CallExpression at Kotlin line 163");
    }

    pub fn default_set_reports_a_malformed_checker_selection_set_as_schematically_invalid(&self, selections: String) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 179").trim_indent());
        let checker_executor_factory = MockCheckerExecutorFactory::new(None, map_of(todo!("translate BinaryExpression at Kotlin line 187")));
        todo!("translate CallExpression at Kotlin line 189");
    }

    pub fn fails_on_node_resolver_validator_failure(&self) {
        todo!("translate CallExpression at Kotlin line 197");
    }

    pub fn fails_on_resolver_executor_validator_failure(&self) {
        todo!("translate CallExpression at Kotlin line 204");
    }

    pub fn fails_on_required_selection_set_validator_failure_for_resolver(&self) {
        todo!("translate CallExpression at Kotlin line 211");
    }

    pub fn fails_on_required_selection_set_validator_failure_for_field_checker(&self) {
        let validator = ExecutorValidator::new(Validator::unvalidated, Validator::invalid, Validator::unvalidated, Validator::unvalidated);
        vec![].to_dispatcher_registry_factory(validator, MockCheckerExecutorFactory::new(map_of(todo!("translate BinaryExpression at Kotlin line 223")))).create(MockSchema::minimal);
    }

    pub fn fails_on_required_selection_set_validator_failure_for_type_checker(&self) {
        let validator = ExecutorValidator::new(Validator::unvalidated, Validator::invalid, Validator::unvalidated, Validator::unvalidated);
        vec![].to_dispatcher_registry_factory(validator, MockCheckerExecutorFactory::new(None, map_of(todo!("translate BinaryExpression at Kotlin line 239")))).create(MockSchema::minimal);
    }

    pub fn fails_on_field_checker_executor_validator_failure(&self) {
        todo!("translate CallExpression at Kotlin line 249");
    }

    pub fn fails_on_type_checker_executor_validator_failure(&self) {
        todo!("translate CallExpression at Kotlin line 261");
    }
}
