// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/config/BackingData.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::schema_analysis::SchemaAnalysis;
use vd_shared_codegen::common_utils::Km;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 9
pub fn is_backing_data_type() -> bool { todo!("property initialization at Kotlin line 9") }

// Kotlin line 13
pub fn is_backing_data_type() -> bool { todo!("property initialization at Kotlin line 13") }

// Kotlin line 17
pub fn codegen_included_fields() -> Vec<Field> { todo!("property initialization at Kotlin line 17") }

// Kotlin line 26
pub fn backing_data() -> Option<BackingData> { todo!("property initialization at Kotlin line 26") }

// Kotlin line 30
#[derive(Debug, Clone, PartialEq)]
pub struct BackingData {
    pub fq_class: String,
}

impl BackingData {
    pub fn new(fq_class: String) -> Self {
        Self { fq_class }
    }
}

pub struct BackingData_Companion {
    pub name: String,
}

impl BackingData_Companion {
    pub fn new() -> Self {
        Self { name: "backingData".to_owned() }
    }

    pub fn parse(&self, dir: AppliedDirective<KotlinAny>) -> BackingData {
        assert!(dir.name == self.name);
        return BackingData::new((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 36")).value);
    }
}

// Kotlin line 41
pub fn backing_data_type(receiver: TypeExpr<KotlinAny>) -> KmType {
    return Km::any::as_type()::todo!("translate CallExpression at Kotlin line 43");
}
