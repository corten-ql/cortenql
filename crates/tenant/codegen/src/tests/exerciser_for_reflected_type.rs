// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/ExerciserForReflectedType.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::composite_field::CompositeField;
use vd_tenant_api::field::Field;
use vd_tenant_api::type_::Type;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::viaduct_schema_extensions::has_reflected_type;

// Kotlin line 11
pub fn exercise_reflection_object(receiver: Exerciser, container: KClass<KotlinAny>, def: TypeDef) {
    check.todo!("translate CallExpression at Kotlin line 16");
    if todo!("translate IsExpression at Kotlin line 22") || todo!("translate IsExpression at Kotlin line 22") {
        check.todo!("translate CallExpression at Kotlin line 23");
    };
}

// Kotlin line 31
fn exercise_type(receiver: Exerciser, prefix: String, exp: TypeDef, type_: KotlinAny) {
    if !check.is_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 37"), type_, format!("{}_TYPE_NOT_TYPE", prefix)) {
        return;
    };
    todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 41");
    check.is_equal_to(exp.name, type_.name, format!("{}_TYPE_NAME", prefix));
}

// Kotlin line 45
fn exercise_fields_object(receiver: Exerciser, prefix: String, exp: TypeDef, fields: KotlinAny) {
    check.todo!("translate CallExpression at Kotlin line 51");
    if todo!("translate IsExpression at Kotlin line 55") {
        exp.fields.todo!("translate CallExpression at Kotlin line 56");
    };
}

// Kotlin line 64
fn exercise_field(receiver: Exerciser, prefix: String, exp: Field, field: KotlinAny) {
    exercise_field(prefix, exp.name, exp.containing_def.name, exp.type_.base_type_def, field);
}

// Kotlin line 79
fn exercise_field(receiver: Exerciser, prefix: String, exp_name: String, exp_containing_name: String, exp_base_type: Option<TypeDef>, field: KotlinAny) {
    if check.is_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 87"), field, format!("{}_FIELD_NOT_FIELD", prefix)) {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 88");
        check.is_equal_to(exp_name, field.name, format!("{}_FIELD_NAME", prefix));
        check.is_equal_to(exp_containing_name, field.containing_type.name, format!("{}_FIELD_CONTAINING_TYPE", prefix));
    };
    if todo!("translate SafeQualifiedExpression at Kotlin line 93") == true {
        if !check.is_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 94"), field, format!("{}_FIELD_NOT_COMPOSITEFIELD", prefix)) {
            return;
        };
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 98");
        check.is_equal_to(exp_base_type.name, field.type_.name, format!("{}_FIELD_TYPE", prefix));
    } else {
        check.is_false(todo!("translate IsExpression at Kotlin line 101"), format!("{}_FIELD_IS_COMPOSITE", prefix));
    };
}
