// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ResolverValueGenTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::arb_ext::map_not_null;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::node_reference::NodeReference;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_shared_mapping::ir::IR;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 29
pub struct ResolverValueGenTest {

}

impl ResolverValueGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_resolver_value_simple(&self) { todo!("translate CallExpression at Kotlin line 32") }

    pub fn field_resolver_value_obj_simple(&self) { todo!("translate CallExpression at Kotlin line 45") }

    pub fn field_resolver_value_excludes_parent_fields(&self) { todo!("translate CallExpression at Kotlin line 58") }

    pub fn field_resolver_value_selective(&self) { todo!("translate CallExpression at Kotlin line 81") }

    pub fn field_resolver_value_selective_subset_stability(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn field_resolver_value_selective_abstract_fields(&self) { todo!("translate CallExpression at Kotlin line 161") }

    pub fn field_resolver_value_result_is_scoped_to_output_selection_set(&self) { todo!("translate CallExpression at Kotlin line 192") }

    pub fn node_resolver_value_simple(&self) { todo!("translate CallExpression at Kotlin line 224") }

    pub fn node_resolver_value_selective(&self) { todo!("translate CallExpression at Kotlin line 241") }

    pub fn node_resolver_value_result_is_scoped_to_output_selection_set(&self) { todo!("translate CallExpression at Kotlin line 271") }

    pub fn node_resolver_value_recursively_nested(&self) { todo!("translate CallExpression at Kotlin line 302") }

    pub fn enum_values(&self) { todo!("translate CallExpression at Kotlin line 327") }

    pub fn id_values(&self) { todo!("translate CallExpression at Kotlin line 345") }

    pub fn id_values_list(&self) { todo!("translate CallExpression at Kotlin line 366") }

    pub fn id_id_value_gen_factory(&self) { todo!("translate CallExpression at Kotlin line 391") }

    pub fn explicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 411") }

    pub fn list_value_size(&self) { todo!("translate CallExpression at Kotlin line 433") }

    pub fn max_value_depth_nullable_recursive_field_exits_with_null(&self) { todo!("translate CallExpression at Kotlin line 456") }

    pub fn max_value_depth_recursive_list_exits_with_empty_list(&self) { todo!("translate CallExpression at Kotlin line 480") }

    pub fn selected_type_bias_interface(&self) { todo!("translate CallExpression at Kotlin line 505") }

    pub fn selected_type_bias_union(&self) { todo!("translate CallExpression at Kotlin line 546") }

    pub fn selected_type_bias_empty(&self) { todo!("translate CallExpression at Kotlin line 588") }

    pub fn selected_type_bias_subset_stability(&self) { todo!("translate CallExpression at Kotlin line 615") }

    fn is_subset(&self, superset: Option<KotlinAny>, subset: Option<KotlinAny>) -> bool { todo!("translate WhenExpression at Kotlin line 1045") }
}

pub struct ResolverValueGenTest_FieldRefs {

}

impl ResolverValueGenTest_FieldRefs {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple(&self) {
        todo!("translate CallExpression at Kotlin line 679");
    }

    pub fn no_self_references(&self) {
        todo!("translate CallExpression at Kotlin line 710");
    }

    pub fn argumented_fields(&self) {
        todo!("translate CallExpression at Kotlin line 734");
    }

    pub fn nullable_position_can_reference_nullable_root(&self) {
        todo!("translate CallExpression at Kotlin line 768");
    }

    pub fn nullable_position_can_reference_non_nullable_root(&self) {
        todo!("translate CallExpression at Kotlin line 799");
    }

    pub fn non_null_position_cannot_reference_nullable_root(&self) {
        todo!("translate CallExpression at Kotlin line 830");
    }

    pub fn mixed_unions(&self) {
        todo!("translate CallExpression at Kotlin line 856");
    }

    pub fn multiple_providers(&self) {
        todo!("translate CallExpression at Kotlin line 892");
    }

    pub fn ref_used_in_list_context(&self) {
        todo!("translate CallExpression at Kotlin line 922");
    }

    pub fn cycle_avoidance(&self) {
        todo!("translate CallExpression at Kotlin line 953");
    }

    pub fn node_ref(&self) {
        todo!("translate CallExpression at Kotlin line 985");
    }
}
