// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/InputTypeDescriptor.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 8
pub struct InputTypeDescriptor {
    pub class_name: String,
    pub fields: Vec<HasDefaultValue>,
    pub def: Option<TypeDef>,
    pub containing_field: Option<Field>,
}

impl InputTypeDescriptor {
    pub fn new(class_name: String, fields: Vec<HasDefaultValue>, def: Option<TypeDef>, containing_field: Option<Field>) -> Self {
        Self { class_name, fields, def, containing_field }
    }
}
