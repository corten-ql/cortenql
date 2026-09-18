// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/BuildExecutionPlanTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 14
pub struct BuildExecutionPlanTest {
    schema: Inferred,
    source_fields: Inferred,
}

impl BuildExecutionPlanTest {
    pub fn new() -> Self {
        Self { schema: EngineSchema::new("type Query { a: Int, b: Int, c: Int, d: Int }".to_owned().as_schema), source_fields: todo!("derive property at Kotlin line 16") }
    }

    pub fn immediate_selections_can_skip_planning_in_the_initial_group(&self) {
        let collected = CollectFields::Result::new(map_of(todo!("translate BinaryExpression at Kotlin line 22")), vec![]);
        assert_false(collected.requires_execution_plan(HashSet::new()));
        assert!(collected.requires_execution_plan(set_of(usage("parent".to_owned()))));
    }

    pub fn planning_scans_collected_fields_once_on_first_use(&self) {
        let input = map_of(todo!("translate BinaryExpression at Kotlin line 30"));
        let mut scans = 0;
        let fields = todo!("translate ObjectLiteralExpression at Kotlin line 32");
        let collected = CollectFields::Result::new(fields, vec![]);
        assert!(collected.requires_execution_plan(set_of(usage("parent".to_owned()))));
        assert_eq!(0, scans);
        assert_false(collected.requires_execution_plan(HashSet::new()));
        assert_false(collected.requires_execution_plan(HashSet::new()));
        assert_eq!(1, scans);
    }

    pub fn inherited_defer_requires_planning_even_with_no_new_usages(&self) {
        let collected = CollectFields::Result::new(map_of(todo!("translate BinaryExpression at Kotlin line 50")), vec![]);
        assert!(collected.requires_execution_plan(HashSet::new()));
    }

    pub fn new_defer_usages_require_planning_even_when_every_field_is_immediate(&self) {
        let collected = CollectFields::Result::new(map_of(todo!("translate BinaryExpression at Kotlin line 57")), vec![usage("empty".to_owned())]);
        assert!(collected.requires_execution_plan(HashSet::new()));
    }

    pub fn empty_input_creates_no_execution_groups(&self) {
        todo!("translate ForExpression at Kotlin line 64");
    }

    pub fn omitted_parent_usages_mean_the_non_deferred_context(&self) {
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 74"), todo!("translate BinaryExpression at Kotlin line 74"));
        let result = BuildExecutionPlan::new(input);
        assert_plan(result, vec!["c".to_owned(), "a".to_owned(), "b".to_owned()], HashMap::new());
        assert_eq!(result, BuildExecutionPlan::new(input, HashSet::new()));
        input.todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn partitions_immediate_unique_and_shared_deferred_fields(&self) {
        let a = usage("A".to_owned());
        let b = usage("B".to_owned());
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 88"), todo!("translate BinaryExpression at Kotlin line 89"), todo!("translate BinaryExpression at Kotlin line 90"), todo!("translate BinaryExpression at Kotlin line 91"));
        let result = BuildExecutionPlan::new(input);
        assert_plan(result, vec!["d".to_owned()], map_of(todo!("translate BinaryExpression at Kotlin line 96"), todo!("translate BinaryExpression at Kotlin line 96"), todo!("translate BinaryExpression at Kotlin line 96")));
        result.new_collected_fields_maps.values.todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn preserves_encounter_order_within_each_partition(&self) {
        let a = usage("A".to_owned());
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 106"), todo!("translate BinaryExpression at Kotlin line 107"), todo!("translate BinaryExpression at Kotlin line 108"), todo!("translate BinaryExpression at Kotlin line 109"));
        assert_plan(BuildExecutionPlan::new(input), vec!["c".to_owned(), "a".to_owned()], map_of(todo!("translate BinaryExpression at Kotlin line 112")));
    }

    pub fn equivalent_usage_sets_share_a_group_regardless_of_occurrence_order(&self) {
        let a = usage("A".to_owned());
        let b = usage("B".to_owned());
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 119"), todo!("translate BinaryExpression at Kotlin line 119"));
        assert_plan(BuildExecutionPlan::new(input), vec![], map_of(todo!("translate BinaryExpression at Kotlin line 121")));
    }

    pub fn only_an_equivalent_parent_set_executes_in_the_current_group(&self) {
        let a = usage("A".to_owned());
        let b = usage("B".to_owned());
        let c = usage("C".to_owned());
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 130"), todo!("translate BinaryExpression at Kotlin line 131"), todo!("translate BinaryExpression at Kotlin line 132"), todo!("translate BinaryExpression at Kotlin line 133"));
        let result = BuildExecutionPlan::new(input, set_of(a.copy(), b.copy()));
        assert_plan(result, vec!["a".to_owned()], map_of(todo!("translate BinaryExpression at Kotlin line 138"), todo!("translate BinaryExpression at Kotlin line 138"), todo!("translate BinaryExpression at Kotlin line 138")));
    }

    pub fn planning_does_not_mutate_input_or_retain_state_between_calls(&self) {
        let a = usage("A".to_owned());
        let b = usage("B".to_owned(), a);
        let collected = field("a".to_owned(), b, a);
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 146"), todo!("translate BinaryExpression at Kotlin line 146"));
        let parent = linked_set_of(a);
        let within_a = BuildExecutionPlan::new(input, parent);
        let at_root = BuildExecutionPlan::new(input);
        let within_a_again = BuildExecutionPlan::new(input, parent);
        assert_plan(within_a, vec!["a".to_owned()], map_of(todo!("translate BinaryExpression at Kotlin line 153")));
        assert_plan(at_root, vec![], map_of(todo!("translate BinaryExpression at Kotlin line 154"), todo!("translate BinaryExpression at Kotlin line 154")));
        assert_eq!(within_a, within_a_again);
        input.keys.to_list().should_contain_exactly("a".to_owned(), "b".to_owned());
        parent.should_contain_exactly(a);
        collected.occurrences.todo!("translate CallExpression at Kotlin line 158").should_contain_exactly(b, a);
    }

    pub fn duplicate_usages_do_not_duplicate_groups_or_discard_occurrences(&self) {
        let a = usage("A".to_owned());
        let collected = field("a".to_owned(), a, a, a.copy());
        let result = BuildExecutionPlan::new(map_of(todo!("translate BinaryExpression at Kotlin line 166")));
        assert_plan(result, vec![], map_of(todo!("translate BinaryExpression at Kotlin line 168")));
        let planned = result.new_collected_fields_maps.get_value(set_of(a)).get_value("a".to_owned());
        assert_same(collected, planned);
        planned.occurrences.todo!("translate CallExpression at Kotlin line 171").should_contain_exactly(a, a, a);
    }

    pub fn fields_with_different_redundant_descendants_share_the_normalized_group(&self) {
        let a = usage("A".to_owned());
        let b = usage("B".to_owned(), a);
        let c = usage("C".to_owned(), b);
        let input = linked_map_of(todo!("translate BinaryExpression at Kotlin line 179"), todo!("translate BinaryExpression at Kotlin line 179"), todo!("translate BinaryExpression at Kotlin line 179"));
        assert_plan(BuildExecutionPlan::new(input), vec![], map_of(todo!("translate BinaryExpression at Kotlin line 181")));
    }

    pub fn unlabeled_directives_are_not_a_single_defer_identity(&self) {
        let a = usage(None);
        let b = usage(None);
        assert_plan(BuildExecutionPlan::new(map_of(todo!("translate BinaryExpression at Kotlin line 190"), todo!("translate BinaryExpression at Kotlin line 190"), todo!("translate BinaryExpression at Kotlin line 190"))), vec![], map_of(todo!("translate BinaryExpression at Kotlin line 192"), todo!("translate BinaryExpression at Kotlin line 192"), todo!("translate BinaryExpression at Kotlin line 192")));
    }

    pub fn the_same_directive_in_different_parent_contexts_has_different_ownership(&self) {
        let defer = mk_defer("shared".to_owned());
        let a = DeferUsage::new(defer, usage("A".to_owned()));
        let b = DeferUsage::new(defer, usage("B".to_owned()));
        assert_plan(BuildExecutionPlan::new(map_of(todo!("translate BinaryExpression at Kotlin line 203"), todo!("translate BinaryExpression at Kotlin line 203"))), vec![], map_of(todo!("translate BinaryExpression at Kotlin line 205"), todo!("translate BinaryExpression at Kotlin line 205")));
    }

    fn usage(&self, label: Option<String>, parent: Option<DeferUsage>) -> Inferred { DeferUsage::new(mk_defer(label), parent) }

    fn field(&self, name: String, usages: Option<DeferUsage>) -> Inferred { CollectedField::new(usages.todo!("translate CallExpression at Kotlin line 217"), self.schema.schema) }

    fn assert_plan(&self, plan: ExecutionPlan, immediate: Vec<String>, deferred: HashMap<HashSet<DeferUsage>, Vec<String>>) {
        plan.collected_fields_map.keys.to_list().should_contain_exactly(immediate);
        plan.new_collected_fields_maps.keys.should_contain_exactly_in_any_order(deferred.keys);
        deferred.todo!("translate CallExpression at Kotlin line 226");
    }
}
