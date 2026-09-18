// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/ReflectedTypeGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::enum_class_builder::EnumClassBuilder;
use vd_shared_codegen::km_property_builder::KmPropertyBuilder;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_codegen::common_utils::name;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;
use crate::viaduct_schema_extensions::has_fields_object;
use crate::viaduct_schema_extensions::has_reflected_type;
use crate::viaduct_schema_extensions::is_root_object_field_eligible;
use crate::viaduct_schema_extensions::path_from_query_root;
use crate::viaduct_schema_extensions::reflected_fields;

// Kotlin line 25
pub fn reflected_type_gen(receiver: GRTClassFilesBuilder, def: TypeDef, container: CustomClassBuilder) -> Inferred { reflected_type_gen(def.name, container) }

// Kotlin line 30
pub fn reflected_type_gen(receiver: GRTClassFilesBuilder, def: TypeDef, container: EnumClassBuilder) {
    ReflectedTypeBuilder::new(self, def.name, container.nested_class_builder(JavaIdName::new(cfg.reflection_name), ClassKind::object))::build();
}

// Kotlin line 41
pub fn reflected_type_gen(receiver: GRTClassFilesBuilder, type_name: String, container: CustomClassBuilder) {
    ReflectedTypeBuilder::new(self, type_name, container.nested_class_builder(JavaIdName::new(cfg.reflection_name), ClassKind::object))::build();
}

// Kotlin line 56
pub struct ReflectedTypeBuilder {
    pub grt_class_files_builder: GRTClassFilesBuilder,
    type_name: String,
    type_builder: CustomClassBuilder,
    grt_type: KmType,
}

impl ReflectedTypeBuilder {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilder, type_name: String, type_builder: CustomClassBuilder) -> Self {
        Self { grt_class_files_builder, type_name, type_builder, grt_type: type_name.km_fqn(grt_class_files_builder.pkg).as_type() }
    }

    pub fn build(&self) {
        build_name_property();
        build_kcls_property();
    }

    fn build_name_property(&self) {
        self.type_builder.add_property(KmPropertyBuilder::new(JavaIdName::new("name".to_owned()), Km::string::as_type(), Km::string::as_type(), false, true)::todo!("translate CallExpression at Kotlin line 88"));
    }

    fn build_kcls_property(&self) {
        Km::kclass::as_type()::todo!("translate CallExpression at Kotlin line 99")::todo!("translate CallExpression at Kotlin line 101");
    }
}

// Kotlin line 128
pub fn fields_object_gen(receiver: GRTClassFilesBuilder, def: TypeDef, container: CustomClassBuilder) {
    if def.has_fields_object {
        FieldsObjectBuilder::new(self, container, def.name.km_fqn(self.pkg).as_type(), reflection_instance_expr(reflected_type_km_name_for_def(def)), def.reflected_fields, def.path_from_query_root(reverse_schema, schema.query_type_def))::build();
    };
}

// Kotlin line 144
pub fn fields_object_gen(receiver: GRTClassFilesBuilder, arguments_simple_name: String, fields: Vec<HasDefaultValue>, container: CustomClassBuilder) {
    let reflection_km_name = arguments_simple_name.km_fqn(self.pkg).append(todo!("translate StringTemplateExpression at Kotlin line 154"));
    FieldsObjectBuilder::new(self, container, arguments_simple_name.km_fqn(self.pkg).as_type(), reflection_instance_expr(reflection_km_name), fields, None)::build();
}

// Kotlin line 165
pub struct FieldsObjectBuilder {
    pub grt_class_files_builder: GRTClassFilesBuilder,
    pub container: CustomClassBuilder,
    grt_type: KmType,
    containing_instance_expr: String,
    fields: Vec<HasDefaultValue>,
    path_to_parent_object: Option<Vec<String>>,
    fields_builder: Inferred,
}

impl FieldsObjectBuilder {
    pub fn new(grt_class_files_builder: GRTClassFilesBuilder, container: CustomClassBuilder, grt_type: KmType, containing_instance_expr: String, fields: Vec<HasDefaultValue>, path_to_parent_object: Option<Vec<String>>) -> Self {
        Self { grt_class_files_builder, container, grt_type, containing_instance_expr, fields, path_to_parent_object, fields_builder: container.nested_class_builder(JavaIdName::new("Fields".to_owned()), ClassKind::object).todo!("translate CallExpression at Kotlin line 177") }
    }

    pub fn build(&self) {
        build_simple_field_property("__typename".to_owned());
        self.fields.todo!("translate CallExpression at Kotlin line 188");
    }

    fn build_simple_field_property(&self, name: String) {
        let field_type = cfg.reflected_field.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 211");
        self.fields_builder.add_property(KmPropertyBuilder::new(JavaIdName::new(name), field_type, field_type, false, true)::todo!("translate CallExpression at Kotlin line 222"));
    }

    fn build_composite_field_property(&self, name: String, unwrapped_field_type: KmType, reflected_type: TypeDef) {
        let field_type = cfg.reflected_composite_field.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 249");
        self.fields_builder.add_property(KmPropertyBuilder::new(JavaIdName::new(name), field_type, field_type, false, true)::todo!("translate CallExpression at Kotlin line 261"));
    }

    fn build_root_object_field_property(&self, field: Field, unwrapped_field_type: KmType, reflected_type: TypeDef) {
        let args_km_type = if field.has_args {
            KmName::new(todo!("translate StringTemplateExpression at Kotlin line 293").replace('.', '/'))::as_type();
        } else {
            cfg.arguments_no_arguments.as_km_name.as_type();
        };
        let field_type = cfg.reflected_root_object_field.as_km_name.as_type().todo!("translate CallExpression at Kotlin line 298");
        self.fields_builder.add_property(KmPropertyBuilder::new(JavaIdName::new(field.name), field_type, field_type, false, true)::todo!("translate CallExpression at Kotlin line 311"));
    }
}

// Kotlin line 340
fn reflected_type_km_name_for_def(receiver: GRTClassFilesBuilder, def: TypeDef) -> KmName { def.as_type_expr().base_type_km_type(self.pkg, self.base_type_mapper, None, false).name.append(todo!("translate StringTemplateExpression at Kotlin line 341")) }

// Kotlin line 343
fn reflection_instance_expr(reflection_km_name: KmName) -> String { todo!("translate CallExpression at Kotlin line 356") }

// Kotlin line 364
pub trait MirrorUtils {
    fn grt_class_files_builder(&self) -> GRTClassFilesBuilder;
    fn grt_type(&self) -> KmType { name.km_fqn(self.grt_class_files_builder.pkg).as_type() }
    fn instance_expr(&self) -> String { reflection_instance_expr(self.grt_class_files_builder.reflected_type_km_name_for_def(self)) }
}
