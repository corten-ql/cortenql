// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/config/BaseTypeMapper.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::km_wrappers::ExternalClassWrapper;
use vd_shared_codegen::km_class_files_builder::KmClassFilesBuilder;
use vd_shared_codegen::names::JavaBinaryName;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 17
pub trait BaseTypeMapper {
    fn map_base_type(&self, type_: TypeExpr<KotlinAny>, pkg: KmName, field: Option<HasDefaultValue>, is_input: bool) -> Option<KmType>;
    fn get_input_variance_for_object(&self) -> Option<KmVariance>;
    fn use_global_id_type_alias(&self) -> bool;
    fn add_schema_grt_reference(&self, def: TypeDef, fqn: KmName, km_class_files_builder: KmClassFilesBuilder);
    fn get_additional_type_mapping(&self) -> HashMap<String, KmName>;
    fn get_global_id_type(&self) -> JavaBinaryName;
}

// Kotlin line 63
pub struct ViaductBaseTypeMapper {
    pub schema: ViaductSchema,
}

impl ViaductBaseTypeMapper {
    pub fn new(schema: ViaductSchema) -> Self {
        Self { schema }
    }

    pub fn map_base_type(&self, type_: TypeExpr<KotlinAny>, pkg: KmName, field: Option<HasDefaultValue>, is_input: bool) -> Option<KmType> {
        let base_type_def = type_.base_type_def;
        if base_type_def.is_backing_data_type {
            return type_.backing_data_type();
        } else { if base_type_def.is_id {
            return type_.id_km_type(pkg, field, is_input);
        } };
        return None;
    }

    pub fn get_input_variance_for_object(&self) -> Option<KmVariance> {
        return KmVariance::invariant;
    }

    pub fn use_global_id_type_alias(&self) -> bool {
        return false;
    }

    pub fn add_schema_grt_reference(&self, def: TypeDef, fqn: KmName, km_class_files_builder: KmClassFilesBuilder) {
        let nested = vec![];
        if def.has_reflected_type {
            nested += ExternalClassWrapper::Nested::new(JavaIdName::new(REFLECTION_NAME), true);
        };
        todo!("translate WhenExpression at Kotlin line 111");
    }

    pub fn get_additional_type_mapping(&self) -> HashMap<String, KmName> {
        return HashMap::new();
    }

    pub fn get_global_id_type(&self) -> JavaBinaryName {
        return JavaBinaryName::new("viaduct.api.globalid.GlobalID".to_owned());
    }

    pub fn id_km_type(&self, pkg: KmName, field: Option<HasDefaultValue>, is_input: bool) -> KmType {
        let id_type_name = self.get_global_id_type().as_km_name;
        let grt_type_name = todo!("translate SafeQualifiedExpression at Kotlin line 157");
        if grt_type_name == None {
            return KmType::new()::todo!("translate CallExpression at Kotlin line 161");
        };
        let grt_base_type_def = todo!("translate CallExpression at Kotlin line 173");
        todo!("translate CallExpression at Kotlin line 176");
        let not_graph_ql_object_type = (grt_base_type_def.kind != ViaductSchema::type_def_kind::object);
        let variance = if is_input && not_graph_ql_object_type {
            KmVariance::out;
        } else {
            KmVariance::invariant;
        };
        return id_type_name.as_type().todo!("translate CallExpression at Kotlin line 187");
    }
}
