// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/InterfaceGen.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::generated_accessor_names::GeneratedAccessorNames;
use vd_shared_codegen::custom_class_builder::CustomClassBuilder;
use vd_shared_codegen::km_utils::getter_name;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::accessor_form::AccessorForm;
use crate::config::cfg;
use crate::backing_data::codegen_included_fields;
use crate::viaduct_schema_extensions::is_node;

// Kotlin line 24
pub fn interface_gen(receiver: GRTClassFilesBuilder, def: Interface) {
    km_class_files_builder.custom_class_builder(ClassKind::interface, def.name.km_fqn(pkg)).todo!("translate CallExpression at Kotlin line 28");
}

// Kotlin line 70
fn add_getter_fun(receiver: CustomClassBuilder, field: Field, pkg: KmName, base_type_mapper: BaseTypeMapper, form: AccessorForm, value_param: Option<KmValueParameter>) -> CustomClassBuilder {
    let method_name = form.method_name(getter_name(field.name));
    let getter = KmFunction::new(method_name)::todo!("translate CallExpression at Kotlin line 78");
    todo!("translate SafeQualifiedExpression at Kotlin line 86");
    self.add_function(getter);
    return self;
}
