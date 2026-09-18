// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/ResolverValidationContract.kt
use std::collections::{HashMap, HashSet};
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::feature_test::run_standard_viaduct_feature_test;
use vd_engine_runtime::missing_resolver_validator::MissingResolversException;

// Kotlin line 15
pub trait ResolverValidationContract {
    fn engine2_enabled(&self) -> bool;
    fn strict_validation_rejects_missing_annotated_nested_field_resolvers(&self) {
        let module = module(HashMap::new());
        let failure = todo!("translate CallExpression at Kotlin line 22");
        assert_eq!(vec!["Item.value".to_owned()], failure.missing_field_resolvers);
        assert_eq!(vec![], failure.missing_node_resolvers);
    }
    fn lenient_validation_permits_backing_data_but_still_reports_absent_fields(&self, backing_data: String) {
        let expected = if backing_data == "value".to_owned() { "backing-data".to_owned() } else { None };
        let fields = if backing_data == "absent".to_owned() { HashMap::new() } else { map_of(todo!("translate BinaryExpression at Kotlin line 33")) };
        module(fields).todo!("translate CallExpression at Kotlin line 34");
    }
    fn module(&self, fields: HashMap<String, Option<KotlinAny>>) -> EngineTestModule { todo!("translate CallExpression at Kotlin line 47") }
}
