// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/UnionGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 11
pub fn union_kotlin_gen(receiver: KotlinGRTFilesBuilder, type_def: Union) -> Inferred { STContents::new(union_st_group, UnionModelImpl::new(type_def, pkg, reflected_type_gen(type_def), fields_object_gen(type_def))) }

// Kotlin line 14
pub trait UnionModel {
    fn pkg(&self) -> String;
    fn class_name(&self) -> String;
    fn reflection(&self) -> String;
    fn fields_object(&self) -> String;
}

// Kotlin line 28
pub fn union_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 29")) }

// Kotlin line 44
pub struct UnionModelImpl {
    type_def: Union,
    pub pkg: String,
    pub reflected_type: STContents,
    pub fields_object: STContents,
    pub reflection: String,
    pub fields_object: String,
    pub class_name: Inferred,
}

impl UnionModelImpl {
    pub fn new(type_def: Union, pkg: String, reflected_type: STContents, fields_object: STContents) -> Self {
        Self { type_def, pkg, reflected_type, fields_object, reflection: reflected_type.to_string(), fields_object: fields_object.to_string(), class_name: type_def.name }
    }
}
