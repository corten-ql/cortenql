// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/runtime/execution/NamespaceTypeContract.kt
use std::collections::{HashMap, HashSet};
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 7
pub trait NamespaceTypeContract {
    fn schema_sdl(&self) -> Inferred { todo!("translate StringTemplateExpression at Kotlin line 9").trim_indent() }
    fn create_test_module(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 27") }
    fn simple_case(&self) {
        assert_query(create_test_module(), "{ listings { availableRoomTypes { id description } } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 56"));
    }
    fn nested_namespace_types(&self) {
        assert_query(create_test_module(), "{ listings { pricing { currencyOptions } } }".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 65"));
    }
}
