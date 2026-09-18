// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/package.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::JavaName;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 7
pub const PKG: &'static str = "pkg";

// Kotlin line 8
pub fn pkg_name() -> Inferred { JavaName::new(pkg) }

// Kotlin line 27
pub fn assert_contains_labels(receiver: FailureCollector, labels: String) -> FailureCollector {
    let exp = labels.to_set();
    let all_labels = todo!("translate CallExpression at Kotlin line 29").to_set();
    todo!("translate CallExpression at Kotlin line 30");
    return self;
}
