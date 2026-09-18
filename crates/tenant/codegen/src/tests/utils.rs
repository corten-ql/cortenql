// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/util/Utils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::BaseTypeMapper;
use crate::base_type_mapper::ViaductBaseTypeMapper;

// Kotlin line 11
pub const EXPECTED_PKG: &'static str = "pkg";

// Kotlin line 13
pub fn assert_kotlin_type_string(receiver: TypeDef, expected: String, is_input: bool, pkg: String, base_type_mapper: BaseTypeMapper) -> Inferred { as_type_expr().assert_kotlin_type_string(expected, None, is_input, pkg, base_type_mapper) }

// Kotlin line 20
pub fn assert_kotlin_type_string(receiver: HasDefaultValue, expected: String, is_input: bool, pkg: String, base_type_mapper: BaseTypeMapper) -> Inferred { type_.assert_kotlin_type_string(expected, self, is_input, pkg, base_type_mapper) }

// Kotlin line 27
pub fn assert_kotlin_type_string(receiver: TypeExpr<KotlinAny>, expected: String, field: Option<HasDefaultValue>, is_input: bool, pkg: String, base_type_mapper: BaseTypeMapper) {
    assert_eq!(expected, km_type(JavaName::new(pkg)::as_km_name, base_type_mapper, field, is_input, false).kotlin_type_string);
}

// Kotlin line 40
pub fn typedef(receiver: ViaductSchema, type_: String) -> TypeDef { todo!("translate PostfixExpression at Kotlin line 40") }

// Kotlin line 42
pub fn expr(receiver: ViaductSchema, type_: String, field: Option<String>) -> TypeExpr<KotlinAny> { typedef(type_).todo!("translate CallExpression at Kotlin line 46") }

// Kotlin line 54
pub fn field(receiver: ViaductSchema, type_: String, field: String) -> Field { todo!("translate PostfixExpression at Kotlin line 57") }
