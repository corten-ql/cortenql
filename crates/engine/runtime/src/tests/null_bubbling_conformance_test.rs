// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/NullBubblingConformanceTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::configs::NullNonNullableWeight;
use vd_shared_arbitrary::configs::ResolverExceptionWeight;

// Kotlin line 18
pub struct NullBubblingConformanceTest {
    cfg: Inferred,
}

impl NullBubblingConformanceTest {
    pub fn new() -> Self {
        Self { cfg: Config::default }
    }

    pub fn multi_field_non_null_bubbling(&self) {
        todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn serial_mutation_execution_with_null_bubbling(&self) {
        let b_fetcher_call_count = AtomicInteger::new();
        todo!("translate CallExpression at Kotlin line 39");
    }

    pub fn trivial_schema_field_resolver_errors(&self) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 61"));
        todo!("translate CallExpression at Kotlin line 62");
    }

    pub fn null_bubbling_in_lists(&self) {
        todo!("translate CallExpression at Kotlin line 76");
    }

    pub fn trivial_schema_arb_non_null_bubbling(&self) {
        todo!("translate CallExpression at Kotlin line 90");
    }

    pub fn experimental_disable_error_propagation_non_null_root_field(&self) {
        todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn experimental_disable_error_propagation_non_null_object_field(&self) {
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn experimental_disable_error_propagation_non_null_list_item(&self) {
        todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn experimental_disable_error_propagation_execution_error(&self) {
        todo!("translate CallExpression at Kotlin line 166");
    }
}
