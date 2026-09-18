// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/Utils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::bit_vector::BitVector;

// Kotlin line 5
pub fn unparse_wrappers<T>(receiver: TypeExpr<T>) -> String {
    let result = StringBuilder::new();
    todo!("translate ForExpression at Kotlin line 21");
    result.append(if base_type_nullable { '?' } else { '!' });
    return result.to_string();
}

// Kotlin line 28
pub fn parse_wrappers(wrappers: String) -> BitVector {
    let sz = wrappers.len();
    if sz == 0 { todo!("map exception to Result at Kotlin line 41") };
    let base_wrapper = wrappers[sz - 1];
    if base_wrapper != '?' && base_wrapper != '!' {
        todo!("map exception to Result at Kotlin line 44");
    };
    if sz == 1 { return ViaductSchema::type_expr::no_wrappers };
    let result = BitVector::new(wrappers.len() - 1);
    todo!("translate ForExpression at Kotlin line 48");
    return result;
}

// Kotlin line 58
pub fn to_type_expr(receiver: ViaductSchema, wrappers: String, base_string: String) -> TypeExpr<TypeDef> {
    let base_type_def = todo!("translate CallExpression at Kotlin line 66");
    let list_nullable = parse_wrappers(wrappers);
    let base_nullable = (wrappers.last() == '?');
    return ViaductSchema::TypeExpr::new(base_type_def, base_nullable, list_nullable);
}

// Kotlin line 74
pub fn is_node() -> bool { todo!("property initialization at Kotlin line 74") }
