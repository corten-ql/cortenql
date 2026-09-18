// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ViaductsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::arb_ext::as_sequence;
use crate::arb_ext::map_not_null;
use crate::checked_arb::with_check;
use vd_engine_wiring::engine_impl::EngineImpl;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_service_api::execution_input::ExecutionInput;
use vd_service_api::execution_result::ExecutionResult;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::schema_configuration::SchemaConfiguration;
use vd_service_runtime::standard_viaduct::StandardViaduct;
use vd_service_runtime::default_global_id_codec::DefaultGlobalIDCodec;

// Kotlin line 57
pub struct ViaductsTest {
    cfg: Inferred,
}

impl ViaductsTest {
    pub fn new() -> Self {
        Self { cfg: Config::default + (todo!("translate BinaryExpression at Kotlin line 60")) + (todo!("translate BinaryExpression at Kotlin line 61")) + (todo!("translate BinaryExpression at Kotlin line 62")) + (todo!("translate BinaryExpression at Kotlin line 63")) + (todo!("translate BinaryExpression at Kotlin line 64")) + (todo!("translate BinaryExpression at Kotlin line 65")) + (todo!("translate BinaryExpression at Kotlin line 66")) + (todo!("translate BinaryExpression at Kotlin line 67")) + (todo!("translate BinaryExpression at Kotlin line 68")) + (todo!("translate BinaryExpression at Kotlin line 69")) + (todo!("translate BinaryExpression at Kotlin line 70")) + (todo!("translate BinaryExpression at Kotlin line 71")) + (todo!("translate BinaryExpression at Kotlin line 72")) }
    }

    pub fn generated_service_constructs_and_executes_the_selected_engine(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 77") }

    pub fn runtime2_rejects_unsupported_generation_configuration_before_sampling(&self) {
        let schema = "extend type Query { x: Int @resolver, y(a: Int): Int @resolver, z(a: Int): Int @resolver }".to_owned().as_viaduct_schema;
        let variables = VariablesResolver::factory::Instrumented::new();
        let config = self.cfg + (todo!("translate BinaryExpression at Kotlin line 96")) + (todo!("translate BinaryExpression at Kotlin line 97")) + (todo!("translate BinaryExpression at Kotlin line 98"));
        Arb::viaduct(schema, config, false)::next(RandomSource::seeded(0));
        assert!(variables.all_resolvers.todo!("translate CallExpression at Kotlin line 100"));
        let failure = todo!("translate CallExpression at Kotlin line 102");
        assert!(failure.message.or_empty().contains("Arb.viaduct(engine2Enabled = true)".to_owned()));
        assert!(failure.message.or_empty().contains("variables callbacks with their own required selection sets".to_owned()));
        assert!(failure.message.or_empty().contains("RequiredSelectionSetWeight.max".to_owned()));
    }

    pub fn runtime2_default_generation_constructs_engines_without_nested_variables_callbacks(&self) { todo!("translate CallExpression at Kotlin line 112") }

    pub fn explicit_portable_configuration_generates_identical_fixtures_for_both_engines(&self) {
        let schema = "extend type Query { x: Int @resolver, y(a: Int): Int @resolver, z(a: Int): Int @resolver }".to_owned().as_viaduct_schema;
        let config = self.cfg + (todo!("translate BinaryExpression at Kotlin line 126")) + (todo!("translate BinaryExpression at Kotlin line 127")) + (todo!("translate BinaryExpression at Kotlin line 128"));
        todo!("translate ForExpression at Kotlin line 129");
    }

    pub fn custom_checker_callbacks_cannot_bypass_runtime2_configuration_validation(&self, type_checker: bool) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 140").as_viaduct_schema;
        let nested = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "source".to_owned()), vec![], true);
        let variables = todo!("translate ObjectLiteralExpression at Kotlin line 145");
        let required = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), format!("policy(value: \{})", provided)), vec![variables], true);
        let key = if type_checker { todo!("translate BinaryExpression at Kotlin line 159") } else { todo!("translate BinaryExpression at Kotlin line 159") };
        let checkers = CheckerExecutor::todo!("translate CallExpression at Kotlin line 160");
        let config = self.cfg + (todo!("translate BinaryExpression at Kotlin line 166")) + (todo!("translate BinaryExpression at Kotlin line 167")) + (todo!("translate BinaryExpression at Kotlin line 168"));
        let failure = todo!("translate CallExpression at Kotlin line 170");
        let location = if type_checker { "type checker Obj".to_owned() } else { "field checker Query.value".to_owned() };
        assert!(failure.message.or_empty().contains(location), failure.message);
        assert!(failure.message.or_empty().contains("variables callbacks with their own required selection sets".to_owned()), failure.message);
    }

    pub fn arb_viaduct_generates_valid_wiring_with_required_selections_and_variables(&self) { todo!("translate CallExpression at Kotlin line 1338") }

    pub fn arb_viaduct_generates_valid_wiring_with_high_rss_weights(&self) { todo!("translate CallExpression at Kotlin line 1349") }

    pub fn arb_viaduct_generates_valid_wiring_for_arbitrary_schemas(&self) { todo!("translate CallExpression at Kotlin line 1365") }

    pub fn dump_rejects_viaducts_not_generated_by_arb_viaduct(&self) {
        let viaduct = StandardViaduct::Builder::new()::with_schema_configuration(SchemaConfiguration::from_schema("type Empty implements Node { id:ID! }".to_owned().as_viaduct_schema))::build();
        let err = todo!("translate CallExpression at Kotlin line 1400");
        assert_eq!("Unsupported operation: only a Viaduct created by Arb.viaduct may be dumped".to_owned(), err.message);
    }
}

pub struct ViaductsTest_FieldResolverTests {

}

impl ViaductsTest_FieldResolverTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 183") }

    pub fn explicit_null_value_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 199") }

    pub fn required_selection_set_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 221") }

    pub fn exercise_required_selections_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 253") }

    pub fn resolver_latency_millis(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 269") }

    pub fn field_resolver_exception_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 292") }

    pub fn selective_resolver_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 312") }

    pub fn deterministic_resolve_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 348") }

    pub fn resolver_field_ref_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 385") }

    pub fn root_field_refs_do_not_form_cycles_with_required_selections(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 422") }

    pub fn field_resolver_returns_its_output_selection_set(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 446") }

    pub fn field_resolver_values_are_stable_when_resolver_scheduling_changes(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 465") }
}

pub struct ViaductsTest_NodeResolverTests {

}

impl ViaductsTest_NodeResolverTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 520") }

    pub fn node_resolver_exception_weight(&self, engine2_enabled: bool) {
        todo!("translate NamedFunction at Kotlin line 544");
        todo!("translate CallExpression at Kotlin line 558");
    }

    pub fn resolver_latency_millis(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 576") }

    pub fn returns_its_output_selection_set(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 605") }

    pub fn selective_resolver_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 632") }

    pub fn deterministic_resolve_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 670") }
}

pub struct ViaductsTest_VariablesResolverTests {

}

impl ViaductsTest_VariablesResolverTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 716") }

    pub fn variables_resolver_exception_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 752") }

    pub fn resolver_latency_millis(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 784") }

    pub fn exercise_required_selections_weight(&self) { todo!("translate CallExpression at Kotlin line 819") }

    pub fn deterministic_resolve_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 841") }
}

pub struct ViaductsTest_CheckerExecutorTest {

}

impl ViaductsTest_CheckerExecutorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn checker_variables_without_required_selections_execute_through_generated_services(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 884") }

    pub fn checker_variables_with_required_selections_retain_runtime_support_and_receive_a_generator_diagnostic(&self, engine2_enabled: bool) {
        let nested = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), "source".to_owned()), vec![], true);
        let variables = VariablesResolver::Instrumented::new(todo!("translate ObjectLiteralExpression at Kotlin line 925"));
        let required = RequiredSelectionSet::new(SelectionsParser::parse("Query".to_owned(), format!("policy(value: \{})", provided)), vec![variables], true);
        let checkers = CheckerExecutor::factory::todo!("translate CallExpression at Kotlin line 939");
        let fields = FieldResolver::factory::Instrumented::new(todo!("translate ObjectLiteralExpression at Kotlin line 947"));
        let generate = todo!("translate LambdaExpression at Kotlin line 957");
        if engine2_enabled {
            let failure = todo!("translate CallExpression at Kotlin line 966");
            assert!(failure.message.or_empty().contains("field checker Query.value".to_owned()));
            assert!(failure.message.or_empty().contains("variables callbacks with their own required selection sets".to_owned()));
        } else {
            let result = todo!("translate CallExpression at Kotlin line 972");
            assert!(result.errors.is_empty(), result.to_specification().to_string());
            assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 974")), result.get_data());
            assert_eq!(set_of(map_of(todo!("translate BinaryExpression at Kotlin line 975"))), variables.recorder.log.todo!("translate CallExpression at Kotlin line 975").to_set());
            assert_eq!(set_of(map_of(todo!("translate BinaryExpression at Kotlin line 976"))), fields.resolver(todo!("translate BinaryExpression at Kotlin line 976")).recorder.log.todo!("translate CallExpression at Kotlin line 976").to_set());
        };
    }

    pub fn each_reachable_checker_reports_its_exception_without_relying_on_downstream_execution(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 983") }

    pub fn field_checker_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1011") }

    pub fn field_checker_weight_skips_parent_fields(&self) { todo!("translate CallExpression at Kotlin line 1034") }

    pub fn type_checker_generation_omits_schema_roots_only_for_runtime2(&self, engine2_enabled: bool) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 1054").as_viaduct_schema;
        let checkers = CheckerExecutor::factory::Instrumented::new();
        Arb::viaduct(schema, cfg + (todo!("translate BinaryExpression at Kotlin line 1062")) + (todo!("translate BinaryExpression at Kotlin line 1062")), engine2_enabled)::next(RandomSource::seeded(parity_seed));
        todo!("translate ForExpression at Kotlin line 1066");
        assert!(todo!("translate BinaryExpression at Kotlin line 1069"));
    }

    pub fn type_checker_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1075") }

    pub fn checker_error_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1103") }

    pub fn checker_exception_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1132") }

    pub fn exercise_required_selections_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1177") }

    pub fn required_selection_set_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1204") }

    pub fn deterministic_resolve_weight(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1241") }

    pub fn instrumented_checker_delegates_required_selection_sets(&self) { todo!("translate CallExpression at Kotlin line 1280") }

    pub fn resolver_latency_millis(&self, engine2_enabled: bool) { todo!("translate CallExpression at Kotlin line 1307") }
}

pub struct ViaductsTest_Companion {
    parity_seed: Inferred,
    pub codec: Inferred,
}

impl ViaductsTest_Companion {
    pub fn new() -> Self {
        Self { parity_seed: default_seed(), codec: DefaultGlobalIDCodec::new() }
    }

    pub fn arb_id(&self, type_name: String) -> Arb<String> { todo!("translate CallExpression at Kotlin line 1413") }
}
