// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/InterfaceGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::km_utils::getter_name;
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::viaduct_schema_extensions::is_node;

// Kotlin line 16
pub fn interface_kotlin_gen(receiver: KotlinGRTFilesBuilder, type_def: Interface) -> Inferred { STContents::new(interface_st_group, InterfaceModelImpl::new(type_def, pkg, reflected_type_gen(type_def), fields_object_gen(type_def), base_type_mapper)) }

// Kotlin line 20
pub trait InterfaceModel {
    fn pkg(&self) -> String;
    fn class_name(&self) -> String;
    fn super_types(&self) -> String;
    fn fields_needing_getter(&self) -> Vec<FieldModel>;
    fn reflection(&self) -> String;
    fn fields_object(&self) -> String;
}

pub struct InterfaceModel_FieldModel {
    pub pkg: String,
    pub field_def: Field,
    pub base_type_mapper: BaseTypeMapper,
    pub getter_name: String,
    pub kotlin_type: String,
    pub kotlin_type_or_null: String,
}

impl InterfaceModel_FieldModel {
    pub fn new(pkg: String, field_def: Field, base_type_mapper: BaseTypeMapper) -> Self {
        Self { pkg, field_def, base_type_mapper, getter_name: getter_name(field_def.name), kotlin_type: field_def.km_type(JavaName::new(pkg)::as_km_name, base_type_mapper).kotlin_type_string, kotlin_type_or_null: if self.kotlin_type.ends_with("?".to_owned()) { self.kotlin_type } else { format!("{}?", self.kotlin_type) } }
    }
}

// Kotlin line 58
pub fn interface_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 60")) }

// Kotlin line 79
pub struct InterfaceModelImpl {
    type_def: Interface,
    pub pkg: String,
    pub reflected_type: STContents,
    pub fields_object: STContents,
    pub base_type_mapper: BaseTypeMapper,
    pub class_name: Inferred,
    pub reflection: String,
    pub fields_object: String,
    pub super_types: Inferred,
    pub fields_needing_getter: Vec<FieldModel>,
}

impl InterfaceModelImpl {
    pub fn new(type_def: Interface, pkg: String, reflected_type: STContents, fields_object: STContents, base_type_mapper: BaseTypeMapper) -> Self {
        Self { type_def, pkg, reflected_type, fields_object, base_type_mapper, class_name: type_def.name, reflection: reflected_type.to_string(), fields_object: fields_object.to_string(), super_types: todo!("translate CallExpression at Kotlin line 91"), fields_needing_getter: type_def.fields.todo!("translate CallExpression at Kotlin line 106").todo!("translate CallExpression at Kotlin line 106") }
    }
}
