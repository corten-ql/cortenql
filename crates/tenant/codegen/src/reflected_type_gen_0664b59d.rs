// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/ReflectedTypeGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::viaduct_schema_extensions::has_fields_object;
use crate::viaduct_schema_extensions::has_reflected_type;
use crate::viaduct_schema_extensions::is_root_object_field_eligible;
use crate::viaduct_schema_extensions::path_from_query_root;
use crate::viaduct_schema_extensions::reflected_fields;

// Kotlin line 19
pub fn reflected_type_gen(receiver: KotlinGRTFilesBuilder, def: TypeDef) -> STContents { STContents::new(st_group, ReflectedTypeModelImpl::new(pkg, def.name, def.reflected_fields, def.has_fields_object, base_type_mapper)) }

// Kotlin line 23
pub fn fields_object_gen(receiver: KotlinGRTFilesBuilder, def: TypeDef) -> STContents {
    let path_to_parent_object = def.path_from_query_root(reverse_schema, schema.query_type_def);
    return STContents::new(fields_st_group, ReflectedTypeModelImpl::new(pkg, def.name, def.reflected_fields, def.has_fields_object, base_type_mapper, path_to_parent_object));
}

// Kotlin line 29
pub fn reflected_type_gen_for_arguments(receiver: KotlinGRTFilesBuilder, class_name: String, fields: Vec<HasDefaultValue>) -> STContents { STContents::new(st_group, ReflectedTypeModelImpl::new(pkg, class_name, fields, true, base_type_mapper)) }

// Kotlin line 40
pub fn fields_object_gen_for_arguments(receiver: KotlinGRTFilesBuilder, class_name: String, fields: Vec<HasDefaultValue>) -> STContents { STContents::new(fields_st_group, ReflectedTypeModelImpl::new(pkg, class_name, fields, true, base_type_mapper, None)) }

// Kotlin line 46
pub trait ReflectedTypeModel {
    fn name(&self) -> String;
    fn grt_fq_name(&self) -> String;
    fn reflected_type_fq_name(&self) -> String;
    fn type_has_fields_object(&self) -> bool;
    fn fields(&self) -> Vec<ReflectedFieldModel>;
}

// Kotlin line 63
pub trait ReflectedFieldModel {
    fn name(&self) -> String;
    fn escaped_name(&self) -> String;
    fn containing_type(&self) -> ReflectedTypeModel;
    fn type_has_reflection(&self) -> bool;
    fn kotlin_type(&self) -> String;
    fn unwrapped_kotlin_type(&self) -> String;
    fn reflected_type_fq_name(&self) -> Option<String>;
    fn is_root_object_field(&self) -> bool;
    fn arguments_type_fq_name(&self) -> Option<String>;
    fn root_field_path_literal(&self) -> Option<String>;
}

// Kotlin line 95
pub fn type_st() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 97")) }

// Kotlin line 106
pub fn fields_st() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 108")) }

// Kotlin line 117
pub fn field_st() -> Inferred { st_template("field(mdl)".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 120")) }

// Kotlin line 155
pub fn st_group() -> Inferred { type_st }

// Kotlin line 156
pub fn fields_st_group() -> Inferred { fields_st + field_st }

// Kotlin line 158
pub struct ReflectedTypeModelImpl {
    pub pkg: String,
    pub name: String,
    pub def_fields: Vec<HasDefaultValue>,
    pub type_has_fields_object: bool,
    pub base_type_mapper: BaseTypeMapper,
    pub path_to_parent_object: Option<Vec<String>>,
    pub grt_fq_name: String,
    pub reflected_type_fq_name: String,
    pub fields: Vec<ReflectedFieldModel>,
}

impl ReflectedTypeModelImpl {
    pub fn new(pkg: String, name: String, def_fields: Vec<HasDefaultValue>, type_has_fields_object: bool, base_type_mapper: BaseTypeMapper, path_to_parent_object: Option<Vec<String>>) -> Self {
        Self { pkg, name, def_fields, type_has_fields_object, base_type_mapper, path_to_parent_object, grt_fq_name: format!("{}.{}", pkg, name), reflected_type_fq_name: todo!("translate StringTemplateExpression at Kotlin line 167"), fields: todo!("derive property at Kotlin line 168") }
    }
}

// Kotlin line 176
pub struct typename {
    pub containing_type: ReflectedTypeModel,
    pub name: String,
    pub escaped_name: String,
    pub type_has_reflection: bool,
    pub kotlin_type: String,
    pub unwrapped_kotlin_type: String,
    pub reflected_type_fq_name: String,
    pub is_root_object_field: bool,
    pub arguments_type_fq_name: Option<String>,
    pub root_field_path_literal: Option<String>,
}

impl typename {
    pub fn new(containing_type: ReflectedTypeModel) -> Self {
        Self { containing_type, name: "__typename".to_owned(), escaped_name: self.name, type_has_reflection: false, kotlin_type: "kotlin.String".to_owned(), unwrapped_kotlin_type: "kotlin.String".to_owned(), reflected_type_fq_name: "null".to_owned(), is_root_object_field: false, arguments_type_fq_name: None, root_field_path_literal: None }
    }
}

// Kotlin line 188
pub struct ReflectedFieldModelImpl {
    pub pkg: String,
    pub containing_type: ReflectedTypeModel,
    pub field: HasDefaultValue,
    pub base_type_mapper: BaseTypeMapper,
    pub path_to_parent_object: Option<Vec<String>>,
    km_pkg: Inferred,
    output_field: Option<Field>,
    pub name: String,
    pub escaped_name: String,
    pub type_has_reflection: bool,
    pub kotlin_type: String,
    pub unwrapped_kotlin_type: String,
    pub reflected_type_fq_name: Option<String>,
    root_object_field: Option<Field>,
    pub is_root_object_field: bool,
    pub arguments_type_fq_name: Option<String>,
    pub root_field_path_literal: Option<String>,
}

impl ReflectedFieldModelImpl {
    pub fn new(pkg: String, containing_type: ReflectedTypeModel, field: HasDefaultValue, base_type_mapper: BaseTypeMapper, path_to_parent_object: Option<Vec<String>>) -> Self {
        Self { pkg, containing_type, field, base_type_mapper, path_to_parent_object, km_pkg: JavaName::new(pkg)::as_km_name, output_field: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 199"), name: field.name, escaped_name: get_escaped_field_name(field.name), type_has_reflection: field.type_.base_type_def.has_reflected_type, kotlin_type: field.km_type(self.km_pkg, base_type_mapper).kotlin_type_string, unwrapped_kotlin_type: field.type_.base_type_def.as_type_expr().km_type(self.km_pkg, base_type_mapper, field, false, false).kotlin_type_string.trim_end('?'), reflected_type_fq_name: if self.type_has_reflection {
        todo!("translate StringTemplateExpression at Kotlin line 212");
    } else {
        None;
    }, root_object_field: todo!("translate SafeQualifiedExpression at Kotlin line 220"), is_root_object_field: self.root_object_field != None, arguments_type_fq_name: todo!("translate SafeQualifiedExpression at Kotlin line 224"), root_field_path_literal: if self.is_root_object_field {
        (todo!("translate PostfixExpression at Kotlin line 230") + field.name).todo!("translate CallExpression at Kotlin line 230");
    } else {
        None;
    } }
    }
}
