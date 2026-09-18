// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/InputGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::km_utils::kotlin_type_string;
use vd_shared_codegen::st_utils::STContents;
use vd_shared_codegen::names::JavaName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::input_type_factory_config::InputTypeFactoryConfig;
use crate::connection_arguments_info::ConnectionArgumentsInfo;

// Kotlin line 14
pub fn input_kotlin_gen(receiver: KotlinGRTFilesBuilder, desc: InputTypeDescriptor, tagging_interface: String, field: Option<Field>) -> STContents {
    let connection_info = ConnectionArgumentsInfo::from(field);
    let reflected_type = todo!("translate WhenExpression at Kotlin line 31");
    let fields_object = todo!("translate WhenExpression at Kotlin line 36");
    let synthesized_connection_args = todo!("translate SafeQualifiedExpression at Kotlin line 46").unwrap_or_else(|| HashSet::new());
    return STContents::new(input_st_group, InputModelImpl::new(pkg, desc.class_name, desc.fields, tagging_interface, reflected_type, fields_object, base_type_mapper, todo!("translate SafeQualifiedExpression at Kotlin line 57").unwrap_or_else(|| "".to_owned()), connection_info.override_field_names, desc.containing_field, synthesized_connection_args));
}

// Kotlin line 65
pub trait InputModel {
    fn pkg(&self) -> String;
    fn class_name(&self) -> String;
    fn fields(&self) -> Vec<FieldModel>;
    fn tagging_interface(&self) -> String;
    fn input_type_call(&self) -> String;
    fn reflection(&self) -> String;
    fn fields_object(&self) -> String;
    fn connection_arguments_supertype(&self) -> String;
}

pub struct InputModel_FieldModel {
    pub escaped_name: String,
    pub kotlin_type: String,
    pub override_keyword: String,
}

impl InputModel_FieldModel {
    pub fn new(escaped_name: String, kotlin_type: String, override_keyword: String) -> Self {
        Self { escaped_name, kotlin_type, override_keyword }
    }
}

pub struct InputModel_FieldModel_Companion {

}

impl InputModel_FieldModel_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn synthesized_connection_arg(&self, arg_name: String) -> FieldModel {
        let kotlin_type = todo!("translate WhenExpression at Kotlin line 120");
        return FieldModel::new(get_escaped_field_name(arg_name), kotlin_type, "final override ".to_owned());
    }
}

// Kotlin line 131
pub fn input_st_group() -> Inferred { st_template(todo!("translate StringTemplateExpression at Kotlin line 133")) }

// Kotlin line 198
pub struct InputModelImpl {
    pub pkg: String,
    pub class_name: String,
    pub field_defs: Vec<HasDefaultValue>,
    pub tagging_interface: String,
    pub reflected_type: Option<STContents>,
    pub fields_object: Option<STContents>,
    pub base_type_mapper: BaseTypeMapper,
    pub connection_arguments_supertype: String,
    pub override_field_names: HashSet<String>,
    pub containing_field: Option<Field>,
    pub synthesized_connection_args: HashSet<String>,
    pub fields: Vec<FieldModel>,
    pub reflection: String,
    pub fields_object: String,
    input_type_method: String,
    pub input_type_call: String,
}

impl InputModelImpl {
    pub fn new(pkg: String, class_name: String, field_defs: Vec<HasDefaultValue>, tagging_interface: String, reflected_type: Option<STContents>, fields_object: Option<STContents>, base_type_mapper: BaseTypeMapper, connection_arguments_supertype: String, override_field_names: HashSet<String>, containing_field: Option<Field>, synthesized_connection_args: HashSet<String>) -> Self {
        Self { pkg, class_name, field_defs, tagging_interface, reflected_type, fields_object, base_type_mapper, connection_arguments_supertype, override_field_names, containing_field, synthesized_connection_args, fields: field_defs.todo!("translate CallExpression at Kotlin line 211") + synthesized_connection_args.todo!("translate CallExpression at Kotlin line 213"), reflection: todo!("translate SafeQualifiedExpression at Kotlin line 214").unwrap_or_else(|| "".to_owned()), fields_object: todo!("translate SafeQualifiedExpression at Kotlin line 215").unwrap_or_else(|| "".to_owned()), input_type_method: InputTypeFactoryConfig::get_factory_method_name(tagging_interface), input_type_call: if containing_field != None {
        todo!("translate StringTemplateExpression at Kotlin line 218");
    } else {
        todo!("translate StringTemplateExpression at Kotlin line 220");
    } }
    }
}
