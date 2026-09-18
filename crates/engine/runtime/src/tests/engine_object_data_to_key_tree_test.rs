// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/EngineObjectDataToKeyTreeTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::resolution_policy::ResolutionPolicy;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::node_engine_object_data_impl::NodeEngineObjectDataImpl;
use crate::object_root_field_reference::ObjectRootFieldReference;
use crate::key_tree::KeyTree;
use crate::tests::key_tree_builder::KeyTreeBuilder;
use crate::key_tree::KeyTreeFilter;
use crate::tests::key_tree_builder::build;

// Kotlin line 30
pub struct EngineObjectDataToKeyTreeTest {

}

impl EngineObjectDataToKeyTreeTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn lazy_nested_values_constrain_only_their_own_concrete_type(&self, reversed: bool) {
        todo!("translate CallExpression at Kotlin line 34");
    }

    pub fn coverage_discovery_does_not_await_nested_root_field_references(&self, requested: bool) {
        todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn nested_polymorphic_fields_retain_coverage_across_list_items(&self) {
        todo!("translate CallExpression at Kotlin line 84");
    }

    pub fn nested_polymorphic_coverage_requires_fields_on_every_occurrence_of_their_concrete_type(&self) {
        todo!("translate CallExpression at Kotlin line 110");
    }

    pub fn nested_nulls_and_empty_lists_do_not_restrict_supplied_fields(&self) {
        todo!("translate CallExpression at Kotlin line 137");
    }

    pub fn generated_nested_list_coverage_matches_fields_shared_by_each_concrete_type(&self) {
        todo!("translate CallExpression at Kotlin line 168");
    }

    pub fn coverage_discovery_skips_fields_the_reader_cannot_inspect(&self) {
        todo!("translate CallExpression at Kotlin line 347");
    }
}

pub struct EngineObjectDataToKeyTreeTest_ResolutionPolicies {

}

impl EngineObjectDataToKeyTreeTest_ResolutionPolicies {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parent_managed_root_keeps_supplied_fields_and_stops_at_standard_children(&self) {
        todo!("translate CallExpression at Kotlin line 211");
    }

    pub fn nested_parent_managed_objects_cover_supplied_resolver_fields_and_inherit_ownership(&self) {
        todo!("translate CallExpression at Kotlin line 230");
    }

    pub fn standard_resolution_children_of_parent_managed_objects_keep_independent_ownership(&self) {
        todo!("translate CallExpression at Kotlin line 251");
    }

    pub fn nested_standard_children_constrain_siblings_of_the_same_concrete_type(&self) {
        todo!("translate CallExpression at Kotlin line 275");
    }

    pub fn stopped_traversal_constrains_children_supplied_by_parent_managed_siblings(&self) {
        todo!("translate CallExpression at Kotlin line 295");
    }

    pub fn parent_managed_nulls_and_empty_lists_keep_requested_resolver_fields(&self) {
        todo!("translate CallExpression at Kotlin line 309");
    }

    pub fn mixed_ownership_list_items_only_cover_fields_common_to_every_item(&self) {
        todo!("translate CallExpression at Kotlin line 330");
    }
}

pub struct EngineObjectDataToKeyTreeTest_NullData {

}

impl EngineObjectDataToKeyTreeTest_NullData {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn null_keeps_selections(&self) {
        todo!("translate CallExpression at Kotlin line 370");
    }

    pub fn null_filters_children(&self) {
        todo!("translate CallExpression at Kotlin line 381");
    }
}

pub struct EngineObjectDataToKeyTreeTest_FilterTraversal {

}

impl EngineObjectDataToKeyTreeTest_FilterTraversal {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn keeping_a_composite_field_without_children_does_not_read_its_value(&self) {
        todo!("translate CallExpression at Kotlin line 405");
    }

    pub fn null_data_honors_keeping_a_field_without_children(&self) {
        todo!("translate CallExpression at Kotlin line 426");
    }

    pub fn aliases_of_the_same_field_can_drop_stop_or_recurse_independently(&self) {
        todo!("translate CallExpression at Kotlin line 442");
    }
}

pub struct EngineObjectDataToKeyTreeTest_Fields {

}

impl EngineObjectDataToKeyTreeTest_Fields {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_object_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 477");
    }

    pub fn returned_field_is_added(&self) {
        todo!("translate CallExpression at Kotlin line 488");
    }

    pub fn scalar_is_not_read(&self) {
        todo!("translate CallExpression at Kotlin line 499");
    }

    pub fn unknown_field_is_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 514");
    }

    pub fn response_alias_is_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 521");
    }

    pub fn alias_and_arguments_are_kept(&self) {
        todo!("translate CallExpression at Kotlin line 532");
    }

    pub fn matching_arguments_keep_aliases(&self) {
        todo!("translate CallExpression at Kotlin line 543");
    }

    pub fn different_arguments_drop_field(&self) {
        todo!("translate CallExpression at Kotlin line 555");
    }

    pub fn unselected_arguments_drop_field(&self) {
        todo!("translate CallExpression at Kotlin line 567");
    }

    pub fn blocked_field_is_dropped(&self) {
        todo!("translate CallExpression at Kotlin line 574");
    }
}

pub struct EngineObjectDataToKeyTreeTest_Objects {

}

impl EngineObjectDataToKeyTreeTest_Objects {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn returned_object_is_added(&self) {
        todo!("translate CallExpression at Kotlin line 588");
    }

    pub fn missing_object_field_is_dropped(&self) {
        todo!("translate CallExpression at Kotlin line 605");
    }

    pub fn null_object_keeps_selections(&self) {
        todo!("translate CallExpression at Kotlin line 628");
    }

    pub fn other_value_keeps_parent(&self) {
        todo!("translate CallExpression at Kotlin line 641");
    }

    pub fn blocked_object_is_not_read(&self) {
        todo!("translate CallExpression at Kotlin line 657");
    }

    pub fn aliases_share_fields(&self) {
        todo!("translate CallExpression at Kotlin line 668");
    }

    pub fn aliases_are_credited_only_with_children_their_own_value_returned(&self) {
        todo!("translate CallExpression at Kotlin line 698");
    }

    pub fn aliases_that_read_the_same_object_share_argument_children(&self) {
        todo!("translate CallExpression at Kotlin line 728");
    }

    pub fn aliases_are_not_credited_with_children_only_their_siblings_requested(&self) {
        todo!("translate CallExpression at Kotlin line 758");
    }

    pub fn aliases_are_not_credited_with_aliased_scalars_only_their_siblings_requested(&self) {
        todo!("translate CallExpression at Kotlin line 780");
    }

    pub fn aliases_that_read_the_same_object_walk_it_once(&self) {
        todo!("translate CallExpression at Kotlin line 802");
    }

    pub fn alias_the_reader_reports_missing_is_dropped(&self) {
        todo!("translate CallExpression at Kotlin line 836");
    }

    pub fn blocked_alias_is_dropped(&self) {
        todo!("translate CallExpression at Kotlin line 862");
    }

    pub fn nested_field_uses_nested_level(&self) {
        todo!("translate CallExpression at Kotlin line 892");
    }

    pub fn unknown_object_keeps_parent(&self) {
        todo!("translate CallExpression at Kotlin line 912");
    }
}

pub struct EngineObjectDataToKeyTreeTest_Lists {

}

impl EngineObjectDataToKeyTreeTest_Lists {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_list_keeps_selections(&self) {
        todo!("translate CallExpression at Kotlin line 937");
    }

    pub fn null_list_values_are_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 946");
    }

    pub fn other_list_values_are_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 955");
    }

    pub fn common_fields_are_kept(&self) {
        todo!("translate CallExpression at Kotlin line 964");
    }

    pub fn different_fields_keep_parent(&self) {
        todo!("translate CallExpression at Kotlin line 990");
    }

    pub fn common_objects_keep_field(&self) {
        todo!("translate CallExpression at Kotlin line 1014");
    }

    pub fn types_are_checked_separately(&self) {
        todo!("translate CallExpression at Kotlin line 1034");
    }

    pub fn missing_type_keeps_selections(&self) {
        todo!("translate CallExpression at Kotlin line 1055");
    }

    pub fn new_type_adds_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1078");
    }

    pub fn nested_lists_are_flattened(&self) {
        todo!("translate CallExpression at Kotlin line 1095");
    }

    pub fn unknown_list_type_is_ignored(&self) {
        todo!("translate CallExpression at Kotlin line 1113");
    }

    pub fn list_field_uses_nested_level(&self) {
        todo!("translate CallExpression at Kotlin line 1132");
    }

    pub fn nodes_limit_common_fields(&self) {
        todo!("translate CallExpression at Kotlin line 1149");
    }
}

pub struct EngineObjectDataToKeyTreeTest_Nodes {

}

impl EngineObjectDataToKeyTreeTest_Nodes {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_adds_id(&self) {
        todo!("translate CallExpression at Kotlin line 1178");
    }

    pub fn node_keeps_only_id(&self) {
        todo!("translate CallExpression at Kotlin line 1189");
    }

    pub fn node_keeps_id_alias(&self) {
        todo!("translate CallExpression at Kotlin line 1204");
    }

    pub fn root_id_can_be_blocked(&self) {
        todo!("translate CallExpression at Kotlin line 1215");
    }

    pub fn nested_id_is_kept(&self) {
        todo!("translate CallExpression at Kotlin line 1229");
    }

    pub fn node_without_id_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 1255");
    }

    pub fn unknown_node_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 1262");
    }
}

pub struct EngineObjectDataToKeyTreeTest_SchemaTypes {

}

impl EngineObjectDataToKeyTreeTest_SchemaTypes {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unknown_type_is_empty(&self) {
        todo!("translate CallExpression at Kotlin line 1275");
    }

    pub fn matching_type_name_works(&self) {
        todo!("translate CallExpression at Kotlin line 1285");
    }
}

pub struct EngineObjectDataToKeyTreeTest_Fixture {
    pub schema_sdl: String,
    pub test: Inferred,
    schema: Inferred,
    pub foo: GraphQLObjectType,
    pub bar: GraphQLObjectType,
    pub read_by_response_key: MaterializedFieldValueReader,
}

impl EngineObjectDataToKeyTreeTest_Fixture {
    pub fn new(schema_sdl: String, test: Inferred) -> Self {
        Self { schema_sdl, test, schema: schema_sdl.as_viaduct_schema, foo: todo!("derive property at Kotlin line 1305"), bar: todo!("derive property at Kotlin line 1307"), read_by_response_key: todo!("derive property at Kotlin line 1309") }
    }

    pub fn bar_list_selections(&self) -> KeyTree { todo!("translate CallExpression at Kotlin line 1322") }

    pub fn tree(&self, build: Inferred) -> KeyTree { KeyTree::build(self.schema, build) }

    pub fn data(&self, type_: GraphQLObjectType, values: (String, Option<KotlinAny>)) -> EngineObjectData { ResolvedEngineObjectData::new(type_, map_of(values)) }

    pub fn policy_reader(&self, policies: (EngineObjectData, ResolutionPolicy)) -> MaterializedFieldValueReader { todo!("translate ObjectLiteralExpression at Kotlin line 1336") }

    pub fn node(&self, type_: GraphQLObjectType) -> EngineObjectData { NodeEngineObjectDataImpl::new("1".to_owned(), type_, DispatcherRegistry::empty) }

    pub fn data_without_readable_values(&self, type_: GraphQLObjectType, fields: String) -> EngineObjectData { todo!("translate ObjectLiteralExpression at Kotlin line 1360") }

    pub fn data_without_readable_selections(&self, type_: GraphQLObjectType) -> EngineObjectData { todo!("translate ObjectLiteralExpression at Kotlin line 1371") }

    pub fn assert_tree(&self, expected: KeyTree, data: Option<EngineObjectData>, selections: KeyTree, filter: KeyTreeFilter, field_value_reader: MaterializedFieldValueReader, resolution_policy: ResolutionPolicy, timeout: Duration) -> Inferred { todo!("translate CallExpression at Kotlin line 1389") }

    fn object_type(&self, name: String) -> GraphQLObjectType { check_not_null(self.schema.schema.get_object_type(name)) }
}
