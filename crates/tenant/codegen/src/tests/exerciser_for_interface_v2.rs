// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForInterfaceV2.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub fn exercise_interface(receiver: Exerciser, expected: Interface) {
    let cls = check.todo!("translate CallExpression at Kotlin line 6");
    cls.unwrap_or_else(|| return);
    exercise_reflection_object(cls.kotlin, expected);
}
