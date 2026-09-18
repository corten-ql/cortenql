// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/mocks/ScriptedEngineTestModuleTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_selection_set::EngineSelectionSet;
use crate::resolve_selection_set_options::ResolveSelectionSetOptions;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::selections_parser::SelectionsParser;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;
use crate::variable_definitions::VariableFromArgumentDefinitions;
use crate::variable_definitions::VariableFromFieldDefinitions;
use crate::tests::resolver_test_dsl_conformance::ResolverTestDslConformance;
use crate::tests::resolver_test_dsl::from_dsl;
use vd_engine_runtime::tests::context_mocks::ContextMocks;

// Kotlin line 29
pub struct ScriptedEngineTestModuleTest {

}

impl ScriptedEngineTestModuleTest {
    pub fn new() -> Self {
        Self {  }
    }

// REVIEW excluded engine selector:     pub fn malformed_outputs_conform_to_the_shared_dsl_contract(&self, engine2: bool) {
        ResolverTestDslConformance::rejected_outputs::todo!("translate CallExpression at Kotlin line 33");
    }

// REVIEW excluded engine selector:     pub fn abstract_outputs_resolve_concrete_types_before_selective_projection(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 48"))::todo!("translate CallExpression at Kotlin line 58");
    }

// REVIEW excluded engine selector:     pub fn node_scripts_cannot_supply_their_own_identity(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 68"))::todo!("translate CallExpression at Kotlin line 72");
    }

    pub fn variable_declarations_conform_to_the_shared_dsl_contract(&self) {
        ResolverTestDslConformance::rejected_declarations::todo!("translate CallExpression at Kotlin line 81");
        ResolverTestDslConformance::accepted_declarations::todo!("translate CallExpression at Kotlin line 84");
    }

    pub fn checker_declarations_conform_to_the_shared_dsl_contract(&self) {
        ResolverTestDslConformance::rejected_checker_declarations::todo!("translate CallExpression at Kotlin line 89");
    }

// REVIEW excluded engine selector:     pub fn accepted_checker_declarations_execute_with_pair_local_variables(&self, engine2: bool) {
        ResolverTestDslConformance::accepted_checker_declarations::todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn path_variables_cannot_shadow_field_arguments(&self) {
        let failure = todo!("translate CallExpression at Kotlin line 106");
        assert!(todo!("translate PostfixExpression at Kotlin line 117").contains("pathVars may not redefine field arguments".to_owned()), failure.message);
    }

// REVIEW excluded engine selector:     pub fn explicit_throws_fail_resolvers_checkers_and_providers_with_source_diagnostics(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 124"))::todo!("translate CallExpression at Kotlin line 136");
    }

    pub fn scripted_modules_retain_the_feature_harness_schema_defaults(&self) {
        let schema = EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 154"))::full_schema::schema;
        let native_schema = create_schema_with_wiring("extend type Query { x: Int } type Item implements Node { id: ID! }".to_owned()).schema;
        assert_eq!(native_schema.query_type.field_definitions.todo!("translate CallExpression at Kotlin line 157"), schema.query_type.field_definitions.todo!("translate CallExpression at Kotlin line 157"));
        let node_scope = schema.get_type_as("Node".to_owned()).get_applied_directive("scope".to_owned());
        assert!(node_scope != None);
        assert_eq!(native_schema.get_type_as("Node".to_owned()).get_applied_directive("scope".to_owned()).get_argument("to".to_owned()).get_value(), node_scope.get_argument("to".to_owned()).get_value());
    }

// REVIEW excluded engine selector:     pub fn scripted_and_native_executors_share_one_module(&self, engine2: bool) {
        let checks = java.util.concurrent.ConcurrentLinkedQueue::new();
        let module = EngineTestModule::todo!("translate CallExpression at Kotlin line 170");
        module.todo!("translate CallExpression at Kotlin line 198");
        assert_eq!(set_of("field".to_owned(), "type".to_owned()), checks.to_set());
    }

    pub fn scripted_and_native_declarations_cannot_replace_each_other(&self) {
        let schema_sdl = todo!("translate StringTemplateExpression at Kotlin line 207");
        let field_resolver = todo!("translate CallExpression at Kotlin line 211");
        assert!(todo!("translate PostfixExpression at Kotlin line 214").contains("Duplicate scripted/native field resolver".to_owned()));
        let node_resolver = todo!("translate CallExpression at Kotlin line 215");
        assert!(todo!("translate PostfixExpression at Kotlin line 220").contains("Duplicate scripted/native node resolver".to_owned()));
        let field_checker = todo!("translate CallExpression at Kotlin line 221");
        assert!(todo!("translate PostfixExpression at Kotlin line 224").contains("Duplicate scripted/native field checker".to_owned()));
        let type_checker = todo!("translate CallExpression at Kotlin line 225");
        assert!(todo!("translate PostfixExpression at Kotlin line 228").contains("Duplicate scripted/native type checker".to_owned()));
    }

// REVIEW excluded engine selector:     pub fn scripted_executors_run_through_module_bootstrap_in_both_engines(&self, engine2: bool) {
        let module = EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 235"));
        assert!(module.field_resolver_executors.todo!("translate CallExpression at Kotlin line 244"));
        module.todo!("translate CallExpression at Kotlin line 245");
    }

// REVIEW excluded engine selector:     pub fn explicit_argument_and_field_sources_retain_provenance(&self, engine2: bool) {
        let module = EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 255"));
        let executor = module.field_resolver_executors.todo!("translate CallExpression at Kotlin line 272").second;
        assert_eq!(VariableFromArgumentDefinitions::new(map_of(todo!("translate BinaryExpression at Kotlin line 273"))), executor.argument_variables);
        assert_eq!(VariableFromFieldDefinitions::new(map_of(todo!("translate BinaryExpression at Kotlin line 274"))), executor.object_field_variables);
        module.todo!("translate CallExpression at Kotlin line 275");
    }

// REVIEW excluded engine selector:     pub fn checker_pairs_have_independent_variables_and_raw_reads(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 284"))::todo!("translate CallExpression at Kotlin line 297");
    }

// REVIEW excluded engine selector:     pub fn nested_queries_support_variables_fragments_and_direct_object_returns(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 310"))::todo!("translate CallExpression at Kotlin line 317");
    }

    pub fn field_and_node_outputs_preserve_deferred_subquery_read_failures(&self) { todo!("translate CallExpression at Kotlin line 324") }

// REVIEW excluded engine selector:     pub fn node_and_root_references_use_native_executor_boundaries(&self, engine2: bool) {
        todo!("translate ForExpression at Kotlin line 370");
    }

// REVIEW excluded engine selector:     pub fn native_references_to_unregistered_scripted_node_i_ds_fail_descriptively(&self, engine2: bool) {
        todo!("translate ForExpression at Kotlin line 395");
    }

// REVIEW excluded engine selector:     pub fn reject_rss_reuse_and_aliased_subquery_returns_before_projection(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 423"))::todo!("translate CallExpression at Kotlin line 431");
    }

// REVIEW excluded engine selector:     pub fn nested_mutations_and_argument_providers_keep_execution_semantics(&self, engine2: bool) {
        let calls = java.util.concurrent.atomic.AtomicInteger::new();
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 445"), map_of(todo!("translate BinaryExpression at Kotlin line 458")))::todo!("translate CallExpression at Kotlin line 459");
        assert_eq!(2, calls.get());
    }

// REVIEW excluded engine selector:     pub fn invalid_undemanded_output_is_rejected_and_explicit_errors_become_field_failures(&self, engine2: bool) {
        EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 470"))::todo!("translate CallExpression at Kotlin line 477");
    }

    pub fn script_preparation_rejects_missing_sources_cycles_and_binding_conflicts(&self) {
        todo!("translate ForExpression at Kotlin line 488");
        todo!("translate CallExpression at Kotlin line 495");
        let module = EngineTestModule::from_dsl(todo!("translate StringTemplateExpression at Kotlin line 498"));
        assert_false(module.field_resolver_executors.single().second.is_selective);
    }
}
