// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/bytecode/GRTClassFilesBuilderBase.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_codegen::km_class_files_builder::KmClassFilesBuilder;
use vd_shared_codegen::names::JavaName;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_reverse_schema::ViaductReverseSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_invariants::failure_collector::FailureCollector;
use crate::base_type_mapper::BaseTypeMapper;
use crate::viaduct_schema_extensions::hash_for_sharding;

// Kotlin line 14
pub struct GRTClassFilesBuilderBase {
    pub args: CodeGenArgs,
    pub base_type_mapper: BaseTypeMapper,
    pub is_in_shard: Inferred,
    is_loaded: bool,
    pub schema: ViaductSchema,
    pub reverse_schema: ViaductReverseSchema,
    pub km_class_files_builder: Inferred,
    pub pkg: Inferred,
}

impl GRTClassFilesBuilderBase {
    pub fn new(args: CodeGenArgs) -> Self {
        Self { args, base_type_mapper: todo!("derive property at Kotlin line 33"), is_in_shard: todo!("derive property at Kotlin line 35"), is_loaded: false, schema: todo!("derive property at Kotlin line 41"), reverse_schema: todo!("derive property at Kotlin line 47"), km_class_files_builder: KmClassFilesBuilder::new(args.java_target_version, args.timer), pkg: JavaName::new(args.pkg_for_generated_classes)::as_km_name }
    }

    pub fn get_type(&self, type_: String) -> Option<TypeDef> { self.schema.types[type_] }

    pub fn is_query_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 57") }

    pub fn is_mutation_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 62") }

    pub fn is_subscription_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 67") }

    pub fn init_schema_for_test(&self, schema: ViaductSchema) {
        self.schema = schema;
    }

    pub fn build_classfiles(&self, output_root: File) {
        if !self.is_loaded { todo!("map exception to Result at Kotlin line 78") };
        self.km_class_files_builder.build_classfiles(output_root);
    }

    pub fn build_class_loader(&self) -> ClassLoader {
        if !self.is_loaded { todo!("map exception to Result at Kotlin line 83") };
        return self.km_class_files_builder.build_class_loader();
    }

    pub fn add_all(&self, schema: ViaductSchema) -> GRTClassFilesBuilderBase {
        if self.is_loaded { todo!("map exception to Result at Kotlin line 88") };
        self.schema = schema;
        setup();
        todo!("translate ForExpression at Kotlin line 91");
        subclass_add_all(schema);
        self.is_loaded = true;
        return self;
    }

    pub fn subclass_add_all(&self, schema: ViaductSchema) {

    }

    pub fn add_enum(&self, def: Enum) { todo!("missing body at Kotlin line 119") }

    pub fn add_input(&self, def: Input) { todo!("missing body at Kotlin line 121") }

    pub fn add_interface(&self, def: Interface) { todo!("missing body at Kotlin line 123") }

    pub fn add_object(&self, def: Object) { todo!("missing body at Kotlin line 125") }

    pub fn add_union(&self, def: Union) { todo!("missing body at Kotlin line 127") }

    pub fn is_generated(&self, def: TypeDef) -> bool { todo!("missing body at Kotlin line 129") }

    pub fn setup(&self) {

    }

    pub fn add_schema_grt_reference(&self, def: TypeDef) {
        if def.is_in_shard && is_generated(def) { return };
        let fqn = def.name.km_fqn(self.pkg);
        self.base_type_mapper.add_schema_grt_reference(def, fqn, self.km_class_files_builder);
    }

    pub fn check_invariants(&self, check: FailureCollector, allowed_super_types: HashSet<KmName>) -> FailureCollector { self.km_class_files_builder.check_invariants(check, allowed_super_types) }
}

pub struct GRTClassFilesBuilderBase_Companion {

}

impl GRTClassFilesBuilderBase_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn builder_from(&self, args: CodeGenArgs) -> GRTClassFilesBuilderBase { GRTClassFilesBuilder::new(args) }
}
