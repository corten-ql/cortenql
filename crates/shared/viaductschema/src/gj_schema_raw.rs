// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaRaw.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::bit_vector::BitVector;
use vd_shared_utils::timer::Timer;

// Kotlin line 45
pub fn gj_schema_raw_from_ur_ls(input_files: Vec<URL>) -> SchemaWithData { gj_schema_raw_from_registry(read_types_from_ur_ls(input_files)) }

// Kotlin line 48
pub fn gj_schema_raw_from_files(input_files: Vec<File>, timer: Timer) -> SchemaWithData {
    let type_def_registry = timer.todo!("translate CallExpression at Kotlin line 52");
    return gj_schema_raw_from_registry(type_def_registry, timer);
}

// Kotlin line 56
pub fn gj_schema_raw_from_sdl(sdl: String, timer: Timer) -> SchemaWithData {
    let type_def_registry = timer.todo!("translate CallExpression at Kotlin line 60");
    return gj_schema_raw_from_registry(type_def_registry, timer);
}

// Kotlin line 64
pub fn gj_schema_raw_from_registry(registry: TypeDefinitionRegistry, timer: Timer) -> SchemaWithData { timer.todo!("translate CallExpression at Kotlin line 76") }

// Kotlin line 265
fn root_def(defs: HashMap<String, TypeDef>, schema_def: Option<SchemaDefinition>, std_name: String) -> Option<Object> {
    let name_from_schema = todo!("translate SafeQualifiedExpression at Kotlin line 272");
    let mut result: Option<TypeDef> = todo!("translate SafeQualifiedExpression at Kotlin line 277");
    if result == None {
        result = defs[std_name];
    };
    if result == None { return None };
    todo!("translate CallExpression at Kotlin line 285");
    return result;
}

// Kotlin line 289
pub fn to_applied_directive<D>(receiver: Directive, def: DirectiveDefinition, directive_def: D, type_expr_converter: Box<dyn Fn(Type<KotlinAny>) -> TypeExpr<KotlinAny>>) -> AppliedDirective<D> {
    let args = def.input_value_definitions;
    return ViaductSchema::applied_directive::of(directive_def, args.todo!("translate CallExpression at Kotlin line 297"));
}

// Kotlin line 313
pub fn to_type_expr<T>(receiver: Type<KotlinAny>, create_type_expr: Box<dyn Fn(String, bool, BitVector) -> TypeExpr<T>>) -> TypeExpr<T> {
    let list_nullable = BitVector::Builder::new();
    let mut current_nullable_bit = 1i64;
    let mut t = self;
    todo!("translate WhileExpression at Kotlin line 317");
    return create_type_expr(t.name, (current_nullable_bit == 1i64), list_nullable.build());
}
