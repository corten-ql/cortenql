// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/EnumGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 11
pub fn enum_kotlin_gen(receiver: KotlinGRTFilesBuilder, type_def: Enum) -> Inferred { STContents::new(enum_st_group, EnumModelImpl::new(type_def, pkg, reflected_type_gen(type_def))) }

// Kotlin line 14
pub trait EnumModel {
    fn pkg(&self) -> String;
    fn class_name(&self) -> String;
    fn value_names(&self) -> Vec<String>;
    fn reflection(&self) -> String;
}

// Kotlin line 28
pub fn enum_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 29")) }

// Kotlin line 42
pub struct EnumModelImpl {
    type_def: Enum,
    pub pkg: String,
    pub reflected_type: STContents,
    pub class_name: Inferred,
    pub value_names: Inferred,
    pub reflection: String,
}

impl EnumModelImpl {
    pub fn new(type_def: Enum, pkg: String, reflected_type: STContents) -> Self {
        Self { type_def, pkg, reflected_type, class_name: todo!("derive property at Kotlin line 47"), value_names: todo!("derive property at Kotlin line 48"), reflection: reflected_type.to_string() }
    }
}
