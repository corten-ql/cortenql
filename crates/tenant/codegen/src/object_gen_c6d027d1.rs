// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/ObjectGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::km_utils::getter_name;
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::viaduct_schema_extensions::connection_edge_type_name;
use crate::viaduct_schema_extensions::has_connection_directive;
use crate::viaduct_schema_extensions::has_edge_directive;
use crate::viaduct_schema_extensions::is_node;
use crate::viaduct_schema_extensions::root_object_fields;
use crate::viaduct_schema_extensions::type_of_node_field;

// Kotlin line 19
pub fn object_kotlin_gen(receiver: KotlinGRTFilesBuilder, type_def: Object) -> STContents {
    let connection_info = resolve_connection_info(type_def);
    let model = ObjectModelImpl::new(type_def, pkg, reflected_type_gen(type_def), fields_object_gen(type_def), base_type_mapper, type_def.is_query_type(), type_def.is_mutation_type(), connection_info, root_field_references(type_def));
    let template = if connection_info != None { connection_object_st_group } else { object_st_group };
    return STContents::new(template, model);
}

// Kotlin line 39
fn resolve_connection_info(receiver: KotlinGRTFilesBuilder, type_def: Object) -> Option<ConnectionInfo> {
    if !type_def.has_connection_directive { return None };
    let edge_type_name = todo!("translate CallExpression at Kotlin line 47");
    let edge_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 50").unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 51")));
    let node_type_name = todo!("translate CallExpression at Kotlin line 52");
    return ConnectionInfo::new(edge_type_name, node_type_name);
}

// Kotlin line 59
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionInfo {
    pub edge_type_name: String,
    pub node_type_name: String,
}

impl ConnectionInfo {
    pub fn new(edge_type_name: String, node_type_name: String) -> Self {
        Self { edge_type_name, node_type_name }
    }
}

// Kotlin line 69
pub trait ObjectModel {
    fn pkg(&self) -> String;
    fn class_name(&self) -> String;
    fn super_types(&self) -> String;
    fn fields(&self) -> Vec<FieldModel>;
    fn reflection(&self) -> String;
    fn fields_object(&self) -> String;
    fn root_field_references(&self) -> String;
    fn is_connection(&self) -> bool;
    fn edge_type_name(&self) -> Option<String>;
    fn node_type_name(&self) -> Option<String>;
}

pub struct ObjectModel_FieldModel {
    pub pkg: String,
    pub field_def: Field,
    pub base_type_mapper: BaseTypeMapper,
    pub getter_name: String,
    pub escaped_name: String,
    pub override_keywords: String,
    pub kotlin_type: String,
    pub kotlin_type_or_null: String,
}

impl ObjectModel_FieldModel {
    pub fn new(pkg: String, field_def: Field, base_type_mapper: BaseTypeMapper) -> Self {
        Self { pkg, field_def, base_type_mapper, getter_name: getter_name(field_def.name), escaped_name: get_escaped_field_name(field_def.name), override_keywords: if field_def.is_override { "final override".to_owned() } else { "".to_owned() }, kotlin_type: field_def.km_type(JavaName::new(pkg)::as_km_name, base_type_mapper).kotlin_type_string, kotlin_type_or_null: if self.kotlin_type.ends_with("?".to_owned()) { self.kotlin_type } else { format!("{}?", self.kotlin_type) } }
    }
}

// Kotlin line 129
pub trait RootFieldReferencesModel {
    fn fields(&self) -> Vec<FieldModel>;
    fn fields_with_arguments(&self) -> Vec<FieldModel>;
}

pub struct RootFieldReferencesModel_FieldModel {
    pub pkg: String,
    pub field: Field,
    pub base_type_mapper: BaseTypeMapper,
    pub method_name: String,
    pub return_type: String,
    pub call_class: String,
    pub arguments_receiver_name: String,
    pub arguments_type: String,
    pub arguments: Vec<ArgumentModel>,
    pub has_arguments: bool,
}

impl RootFieldReferencesModel_FieldModel {
    pub fn new(pkg: String, field: Field, base_type_mapper: BaseTypeMapper) -> Self {
        Self { pkg, field, base_type_mapper, method_name: get_escaped_field_name(field.name), return_type: todo!("translate StringTemplateExpression at Kotlin line 139"), call_class: root_field_call_name(field), arguments_receiver_name: root_field_reference_arguments_name(field), arguments_type: todo!("translate StringTemplateExpression at Kotlin line 142"), arguments: field.args.todo!("translate CallExpression at Kotlin line 144"), has_arguments: field.args.is_not_empty() }
    }
}

pub struct RootFieldReferencesModel_ArgumentModel {
    pub pkg: String,
    pub arg: FieldArg,
    pub base_type_mapper: BaseTypeMapper,
    pub arguments_receiver_name: String,
    pub name: String,
    pub type_: String,
}

impl RootFieldReferencesModel_ArgumentModel {
    pub fn new(pkg: String, arg: FieldArg, base_type_mapper: BaseTypeMapper, arguments_receiver_name: String) -> Self {
        Self { pkg, arg, base_type_mapper, arguments_receiver_name, name: get_escaped_field_name(arg.name), type_: arg.km_type(JavaName::new(pkg)::as_km_name, base_type_mapper, true).kotlin_type_string }
    }
}

// Kotlin line 159
pub fn root_field_references_st() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 160")) }

// Kotlin line 213
pub fn object_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 214")) }

// Kotlin line 277
pub fn connection_object_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 278")) }

// Kotlin line 350
pub struct ObjectModelImpl {
    type_def: Object,
    pub pkg: String,
    pub reflected_type_gen: STContents,
    pub fields_object_gen: STContents,
    pub base_type_mapper: BaseTypeMapper,
    is_query_type: bool,
    is_mutation_type: bool,
    connection_info: Option<ConnectionInfo>,
    pub root_field_references: String,
    pub class_name: String,
    pub reflection: String,
    pub fields_object: String,
    pub is_connection: bool,
    pub edge_type_name: Option<String>,
    pub node_type_name: Option<String>,
    pub super_types: String,
    pub fields: Vec<FieldModel>,
}

impl ObjectModelImpl {
    pub fn new(type_def: Object, pkg: String, reflected_type_gen: STContents, fields_object_gen: STContents, base_type_mapper: BaseTypeMapper, is_query_type: bool, is_mutation_type: bool, connection_info: Option<ConnectionInfo>, root_field_references: String) -> Self {
        Self { type_def, pkg, reflected_type_gen, fields_object_gen, base_type_mapper, is_query_type, is_mutation_type, connection_info, root_field_references, class_name: todo!("derive property at Kotlin line 361"), reflection: reflected_type_gen.to_string(), fields_object: fields_object_gen.to_string(), is_connection: connection_info != None, edge_type_name: todo!("translate SafeQualifiedExpression at Kotlin line 368"), node_type_name: todo!("translate SafeQualifiedExpression at Kotlin line 370"), super_types: build_supertypes_list(), fields: type_def.fields.todo!("translate CallExpression at Kotlin line 375") }
    }

    fn build_supertypes_list(&self) -> String {
        let result = vec![cfg.object_grt.to_string()];
        todo!("translate ForExpression at Kotlin line 381");
        if self.type_def.is_node { result.add(cfg.node_object_grt.to_string()) };
        if self.is_query_type { result.add(cfg.query_object_grt.to_string()) };
        if self.is_mutation_type { result.add(cfg.mutation_object_grt.to_string()) };
        if self.type_def.has_edge_directive {
            let node_type_name = self.type_def.type_of_node_field;
            result.add(todo!("translate StringTemplateExpression at Kotlin line 393"));
        };
        todo!("translate SafeQualifiedExpression at Kotlin line 397");
        return result.join_to_string(",".to_owned());
    }
}

// Kotlin line 405
fn root_field_references(receiver: KotlinGRTFilesBuilder, type_def: Object) -> String {
    let fields = type_def.root_object_fields(reverse_schema, schema.query_type_def);
    if fields.is_empty() { return "".to_owned() };
    let model = todo!("translate ObjectLiteralExpression at Kotlin line 409");
    return STContents::new(root_field_references_st, model)::to_string();
}

// Kotlin line 418
fn root_field_reference_arguments_name(field: Field) -> String { field.name.todo!("translate CallExpression at Kotlin line 418") + "Arguments".to_owned() }

// Kotlin line 420
fn root_field_call_name(field: Field) -> String { field.name.todo!("translate CallExpression at Kotlin line 420") + "RootFieldCall".to_owned() }
