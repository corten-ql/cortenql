// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/config/ViaductSchemaExtensions.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_codegen::common_utils::name;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_reverse_schema::ViaductReverseSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 21
pub fn km_type(receiver: HasDefaultValue, pkg: KmName, base_type_mapper: BaseTypeMapper, is_input: bool, use_schema_value_type: bool) -> KmType { type_.km_type(pkg, base_type_mapper, self, is_input, use_schema_value_type) }

// Kotlin line 42
pub fn km_type(receiver: TypeExpr<KotlinAny>, pkg: KmName, base_type_mapper: BaseTypeMapper, field: Option<HasDefaultValue>, is_input: bool, use_schema_value_type: bool) -> KmType {
    let mut result = self.base_type_km_type(pkg, base_type_mapper, field, is_input);
    if use_schema_value_type {
        let base_type = self.base_type_def;
        if !self.is_list && todo!("translate IsExpression at Kotlin line 54") && !base_type.is_connection && !base_type.is_node && !cfg.native_graph_ql_type_to_km_name(base_type_mapper).contains_key(base_type.name) {
            let base_type_name = todo!("translate StringTemplateExpression at Kotlin line 59");
            result = KmType::new()::todo!("translate CallExpression at Kotlin line 60");
        };
    };
    let mut variance = if !is_input {
        KmVariance::invariant;
    } else {
        todo!("translate WhenExpression at Kotlin line 72");
    };
    todo!("translate ForExpression at Kotlin line 92");
    return result;
}

// Kotlin line 104
pub fn base_type_km_type(receiver: HasDefaultValue, pkg: KmName, base_type_mapper: BaseTypeMapper) -> KmType { self.type_.base_type_km_type(pkg, base_type_mapper, self, false) }

// Kotlin line 110
pub fn base_type_km_type(receiver: TypeExpr<KotlinAny>, pkg: KmName, base_type_mapper: BaseTypeMapper, field: Option<HasDefaultValue>, is_input: bool) -> KmType {
    let scalar = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 117");
    if scalar != None && SchemaProvenance::is_plugin_scalar(scalar) {
        return KmType::new()::todo!("translate CallExpression at Kotlin line 119");
    };
    todo!("translate SafeQualifiedExpression at Kotlin line 126");
    let km_name = cfg.native_graph_ql_type_to_km_name(base_type_mapper)[self.base_type_def.name].unwrap_or_else(|| KmName::new(todo!("translate StringTemplateExpression at Kotlin line 130")));
    return KmType::new()::todo!("translate CallExpression at Kotlin line 132");
}

// Kotlin line 140
pub fn has_viaduct_default_value() -> Inferred { todo!("property initialization at Kotlin line 140") }

// Kotlin line 147
pub fn viaduct_default_value() -> Option<KotlinAny> { todo!("property initialization at Kotlin line 147") }

// Kotlin line 170
pub fn hash_for_sharding(receiver: TypeDef) -> i32 {
    let h = name.hash_code();
    return if 0 <= h { h } else { -h };
}

// Kotlin line 175
pub fn is_eligible(receiver: Object, base_type_mapper: BaseTypeMapper) -> bool { is_eligible(base_type_mapper, None) }

// Kotlin line 178
pub fn is_eligible(receiver: Object, base_type_mapper: BaseTypeMapper, schema: Option<ViaductSchema>) -> bool {
    if schema != None {
        if todo!("translate BinaryExpression at Kotlin line 184") || todo!("translate BinaryExpression at Kotlin line 184") || todo!("translate BinaryExpression at Kotlin line 184") {
            return true;
        };
    } else {
        if todo!("translate BinaryExpression at Kotlin line 191") {
            return true;
        };
    };
    return !is_paged_connection && !cfg.native_graph_ql_type_to_km_name(base_type_mapper).contains_key(name);
}

// Kotlin line 201
pub fn is_paged_connection() -> Inferred { todo!("property initialization at Kotlin line 201") }

// Kotlin line 206
pub fn no_args_anywhere(receiver: Interface, field_name: String) -> bool {
    if todo!("translate PostfixExpression at Kotlin line 213").has_args { return false };
    todo!("translate ForExpression at Kotlin line 215");
    return true;
}

// Kotlin line 221
pub fn is_node() -> bool { todo!("property initialization at Kotlin line 221") }

// Kotlin line 228
pub fn is_connection() -> bool { todo!("property initialization at Kotlin line 228") }

// Kotlin line 237
pub fn has_reflected_type() -> bool { todo!("property initialization at Kotlin line 237") }

// Kotlin line 242
pub fn has_fields_object() -> bool { todo!("property initialization at Kotlin line 242") }

// Kotlin line 246
pub fn reflected_fields() -> Vec<HasDefaultValue> { todo!("property initialization at Kotlin line 246") }

// Kotlin line 250
pub fn is_root_object_field_eligible(receiver: Field, path_to_parent_object: Option<Vec<String>>) -> bool { path_to_parent_object != None && !type_.is_list && type_.base_type_def.kind == ViaductSchema::type_def_kind::object }

// Kotlin line 257
pub fn root_object_fields(receiver: Object, reverse_schema: ViaductReverseSchema, query_type_def: Option<Object>) -> Vec<Field> { path_from_query_root(reverse_schema, query_type_def).todo!("translate CallExpression at Kotlin line 261") }

// Kotlin line 265
pub fn path_from_query_root(receiver: TypeDef, reverse_schema: ViaductReverseSchema, query_type_def: Option<Object>) -> Option<Vec<String>> {
    if query_type_def == None { return None };
    let fields = vec![];
    let mut current: TypeDef = self;
    todo!("translate WhileExpression at Kotlin line 282");
    return fields.reversed();
}

// Kotlin line 296
pub fn mutation_namespace_type_names(receiver: ViaductSchema) -> HashSet<String> {
    let root = mutation_type_def.unwrap_or_else(|| return HashSet::new());
    let namespace_type_directive = DefaultSchemaFactory::default_directive::namespace_type::directive_name;
    let result = HashSet::new();
    todo!("translate NamedFunction at Kotlin line 313");
    walk(root);
    return result;
}

// Kotlin line 328
pub fn tenant_module() -> Option<String> { todo!("property initialization at Kotlin line 328") }

// Kotlin line 335
pub fn has_edge_directive() -> bool { todo!("property initialization at Kotlin line 335") }

// Kotlin line 342
pub fn type_of_node_field() -> String { todo!("property initialization at Kotlin line 342") }

// Kotlin line 350
pub fn has_connection_directive() -> bool { todo!("property initialization at Kotlin line 350") }

// Kotlin line 357
pub fn is_selective_resolver() -> bool { todo!("property initialization at Kotlin line 357") }

// Kotlin line 360
pub fn is_batching_resolver() -> bool { todo!("property initialization at Kotlin line 360") }

// Kotlin line 363
pub fn connection_edge_type_name() -> Option<String> { todo!("property initialization at Kotlin line 363") }
