// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/KotlinGRTFilesBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_shared_viaductschema::viaduct_reverse_schema::ViaductReverseSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 7
pub struct KotlinGRTFilesBuilder {
    pub args: KotlinCodeGenArgs,
    pub pkg: Inferred,
    pub base_type_mapper: Inferred,
    is_loaded: bool,
    pub schema: ViaductSchema,
    pub reverse_schema: ViaductReverseSchema,
}

impl KotlinGRTFilesBuilder {
    pub fn new(args: KotlinCodeGenArgs) -> Self {
        Self { args, pkg: args.pkg_for_generated_classes, base_type_mapper: todo!("derive property at Kotlin line 28"), is_loaded: false, schema: todo!("derive property at Kotlin line 32"), reverse_schema: todo!("derive property at Kotlin line 38") }
    }

    pub fn get_type(&self, type_: String) -> Option<TypeDef> { self.schema.types[type_] }

    pub fn is_query_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 51") }

    pub fn is_mutation_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 56") }

    pub fn is_subscription_type(&self) -> bool { todo!("translate BinaryExpression at Kotlin line 61") }

    pub fn init_schema_for_test(&self, schema: ViaductSchema) {
        self.schema = schema;
    }

    pub fn add_all(&self, schema: ViaductSchema) -> KotlinGRTFilesBuilder {
        if self.is_loaded { todo!("map exception to Result at Kotlin line 72") };
        self.schema = schema;
        setup();
        todo!("translate ForExpression at Kotlin line 75");
        subclass_add_all(schema);
        self.is_loaded = true;
        return self;
    }

    pub fn subclass_add_all(&self, schema: ViaductSchema) {

    }

    pub fn add_enum(&self, def: Enum) { todo!("missing body at Kotlin line 100") }

    pub fn add_input(&self, def: Input) { todo!("missing body at Kotlin line 102") }

    pub fn add_interface(&self, def: Interface) { todo!("missing body at Kotlin line 104") }

    pub fn add_object(&self, def: Object) { todo!("missing body at Kotlin line 106") }

    pub fn add_union(&self, def: Union) { todo!("missing body at Kotlin line 108") }

    pub fn setup(&self) {

    }
}

pub struct KotlinGRTFilesBuilder_Companion {

}

impl KotlinGRTFilesBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn builder_from(&self, args: KotlinCodeGenArgs) -> KotlinGRTFilesBuilder { KotlinGRTFilesBuilderImpl::new(args) }
}

// Kotlin line 120
pub fn is_generated() -> bool { todo!("property initialization at Kotlin line 120") }
