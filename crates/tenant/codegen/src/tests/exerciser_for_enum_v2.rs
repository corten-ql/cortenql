// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForEnumV2.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub fn exercise_enum_v2(receiver: Exerciser, expected: Enum) {
    exercise_enum(expected);
    exercise_reflection_object(class_resolver.main_class_for(expected.name).kotlin, expected);
}
