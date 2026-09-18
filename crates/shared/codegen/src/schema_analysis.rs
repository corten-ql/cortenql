// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/SchemaAnalysis.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_utils::tools_string_extensions::capitalize;

// Kotlin line 7
pub struct SchemaAnalysis {
    node_interface_name: String,
    id_scalar_name: String,
    backing_data_scalar_name: String,
    resolver_directive: String,
    id_of_directive: String,
    connection_directive: String,
    edge_directive: String,
    one_of_directive: String,
    pub forward_connection_arg_names: HashSet<String>,
    pub backward_connection_arg_names: HashSet<String>,
    build_time_module_extractor: Inferred,
}

impl SchemaAnalysis {
    pub fn new() -> Self {
        Self { node_interface_name: "Node".to_owned(), id_scalar_name: "ID".to_owned(), backing_data_scalar_name: "BackingData".to_owned(), resolver_directive: "resolver".to_owned(), id_of_directive: "idOf".to_owned(), connection_directive: "connection".to_owned(), edge_directive: "edge".to_owned(), one_of_directive: "oneOf".to_owned(), forward_connection_arg_names: set_of("first".to_owned(), "after".to_owned()), backward_connection_arg_names: set_of("last".to_owned(), "before".to_owned()), build_time_module_extractor: Regex::new("modules/(.*?)/schema/".to_owned()) }
    }

    pub fn is_node(&self, type_def: TypeDef) -> bool { (type_def.name == self.node_interface_name && todo!("translate IsExpression at Kotlin line 45")) || (todo!("translate IsExpression at Kotlin line 46") && type_def.supers.todo!("translate CallExpression at Kotlin line 46")) }

    pub fn is_id_scalar(&self, type_def: TypeDef) -> bool { type_def.kind == ViaductSchema::type_def_kind::scalar && type_def.name == self.id_scalar_name }

    pub fn is_backing_data_type(&self, type_def: TypeDef) -> bool { type_def.kind == ViaductSchema::type_def_kind::scalar && type_def.name == self.backing_data_scalar_name }

    pub fn is_backing_data_field(&self, field: Field) -> bool { is_backing_data_type(field.type_.base_type_def) }

    pub fn resolver_directive_config_or_null(&self, def: Def) -> Option<ResolverDirectiveConfig> {
        let directive = def.applied_directives.todo!("translate CallExpression at Kotlin line 75").unwrap_or_else(|| return None);
        let selective_arg = directive.arguments["isSelective".to_owned()].unwrap_or_else(|| directive.arguments["selective".to_owned()]);
        let is_selective = todo!("translate WhenExpression at Kotlin line 78");
        let batching_arg = directive.arguments["isBatching".to_owned()];
        let is_batching = todo!("translate WhenExpression at Kotlin line 85");
        return ResolverDirectiveConfig::new(is_selective, is_batching);
    }

    pub fn is_selective_resolver(&self, def: Def) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 95").unwrap_or_else(|| false) }

    pub fn is_batching_resolver(&self, def: Def) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 98").unwrap_or_else(|| false) }

    pub fn id_of_type_name(&self, def: Def) -> Option<String> { id_of_type_name(def.applied_directives) }

    fn id_of_type_name(&self, directives: Vec<AppliedDirective<KotlinAny>>) -> Option<String> {
        todo!("translate ForExpression at Kotlin line 108");
        return None;
    }

    pub fn global_id_target_type_name(&self, field: HasDefaultValue) -> Option<String> {
        let containing_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 125");
        let is_node_id_field = field.name == "id".to_owned() && containing_def != None && is_node(containing_def);
        let id_of = id_of_type_name(field.applied_directives);
        return todo!("translate WhenExpression at Kotlin line 129");
    }

    pub fn has_connection_directive(&self, type_def: TypeDef) -> bool { todo!("translate IsExpression at Kotlin line 142") && type_def.has_applied_directive(self.connection_directive) }

    pub fn has_edge_directive(&self, type_def: TypeDef) -> bool { todo!("translate IsExpression at Kotlin line 145") && type_def.has_applied_directive(self.edge_directive) }

    pub fn has_one_of_directive(&self, type_def: TypeDef) -> bool { todo!("translate IsExpression at Kotlin line 151") && type_def.has_applied_directive(self.one_of_directive) }

    pub fn edge_node_type_name(&self, obj: Object) -> String {
        let node_field = obj.field("node".to_owned());
        return todo!("translate CallExpression at Kotlin line 159");
    }

    pub fn connection_edge_type_name(&self, obj: Object) -> Option<String> {
        if !has_connection_directive(obj) { return None };
        let edges_field = obj.field("edges".to_owned()).unwrap_or_else(|| return None);
        return edges_field.type_.base_type_def.name;
    }

    pub fn connection_arguments_direction(&self, field: Field) -> ConnectionArgumentsDirection {
        if !has_connection_directive(field.type_.base_type_def) { return ConnectionArgumentsDirection::none };
        let arg_names = field.args.todo!("translate CallExpression at Kotlin line 193").to_set();
        let has_forward = arg_names.todo!("translate CallExpression at Kotlin line 194");
        let has_backward = arg_names.todo!("translate CallExpression at Kotlin line 195");
        return todo!("translate WhenExpression at Kotlin line 196");
    }

    pub fn connection_argument_required_names(&self, direction: ConnectionArgumentsDirection) -> HashSet<String> { todo!("translate WhenExpression at Kotlin line 223") }

    pub fn synthesized_connection_argument_names(&self, field: Field) -> HashSet<String> { connection_argument_required_names(connection_arguments_direction(field)) - field.args.todo!("translate CallExpression at Kotlin line 237").to_set() }

    pub fn connection_argument_scalar_kind(&self, arg_name: String) -> Option<ConnectionArgScalarKind> { todo!("translate WhenExpression at Kotlin line 245") }

    pub fn resolver_class_name(&self, field_name: String) -> String { field_name.capitalize() }

    pub fn arguments_type_name(&self, containing_type_name: String, field_name: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 271") }

    pub fn arguments_type_name(&self, field: Field) -> String { arguments_type_name(field.containing_def.name, field.name) }

    pub fn build_time_tenant_module(&self, source_name: String) -> Option<String> {
        todo!("translate SafeQualifiedExpression at Kotlin line 285");
        let match_ = self.build_time_module_extractor.find(source_name.replace('\\', '/')).unwrap_or_else(|| return None);
        let module = match_.group_values[1];
        let src_idx = module.index_of("/src/".to_owned());
        return if src_idx >= 0 { module.substring(0, src_idx) } else { module };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaAnalysis_ResolverDirectiveConfig {
    pub is_selective: bool,
    pub is_batching: bool,
}

impl SchemaAnalysis_ResolverDirectiveConfig {
    pub fn new(is_selective: bool, is_batching: bool) -> Self {
        Self { is_selective, is_batching }
    }
}

// Kotlin line 296
pub trait ConnectionArgumentsDirection {

}

// Kotlin line 307
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionArgScalarKind {
    INT,
    STRING
}
