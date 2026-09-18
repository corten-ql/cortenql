// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForEnum.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub fn exercise_enum(receiver: Exerciser, expected: Enum) {
    let actual = class_resolver.main_class_for(expected.name);
    if !check.is_not_null(actual, "ENUM_EXISTS".to_owned()) { return };
    if !check.is_true(actual.is_enum, "ENUM_IS_ENUM".to_owned()) { return };
    expected.values.todo!("translate CallExpression at Kotlin line 15");
}
