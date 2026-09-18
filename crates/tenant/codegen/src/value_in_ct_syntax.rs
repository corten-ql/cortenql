// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/ValueInCtSyntax.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::JavaBinaryName;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub fn value_in_ct_syntax(receiver: TypeExpr<KotlinAny>, value: Option<KotlinAny>, pkg: KmName) -> String { value_in_ct_syntax(self, self.list_depth, value, pkg) }

// Kotlin line 20
pub fn ct_boxed_expr(receiver: TypeExpr<KotlinAny>, unboxed_expr: String) -> String { if self.is_list || self.is_nullable {
    unboxed_expr;
} else {
    todo!("translate WhenExpression at Kotlin line 31");
} }

// Kotlin line 42
fn value_in_ct_syntax(type_: TypeExpr<KotlinAny>, depth: i32, value: Option<KotlinAny>, pkg: KmName) -> String {
    if value == None { return "null".to_owned() };
    if 0 < depth {
        let val_list = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 51");
        if val_list.is_empty() { return "Arrays.asList(new Object[0])".to_owned() };
        let elements = val_list.todo!("translate CallExpression at Kotlin line 53");
        return format!("Arrays.asList(new Object[] { {} })", elements);
    };
    let base_type_def = type_.base_type_def;
    if todo!("translate IsExpression at Kotlin line 61") {
        if todo!("translate IsExpression at Kotlin line 62") {
            return todo!("translate StringTemplateExpression at Kotlin line 63");
        } else {
            todo!("map exception to Result at Kotlin line 65");
        };
    };
    todo!("translate WhenExpression at Kotlin line 69");
}

// Kotlin line 111
fn type_to_ct_syntax(type_def: TypeDef, boxed: bool, pkg: KmName) -> JavaBinaryName { JavaBinaryName::new(todo!("translate WhenExpression at Kotlin line 117")) }
