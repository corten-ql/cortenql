// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/KmClassFilesBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::km_wrappers::ExternalClassWrapper;
use crate::km_wrappers::KmClassTree;
use crate::km_to_ct::build_ct_classes;
use crate::km_wrappers::flatten;
use crate::km_wrappers::map_with_outer;
use crate::names::JavaIdName;
use crate::names::JavaName;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;
use vd_shared_invariants::failure_collector::FailureCollector;
use vd_shared_utils::timer::Timer;

// Kotlin line 24
pub struct KmClassFilesBuilder {
    pub class_file_major_version: Option<i32>,
    pub timer: Timer,
    external_class_wrappers: HashMap<KmName, ExternalClassWrapper>,
    imported_classes: Inferred,
    class_builders: Inferred,
    class_trees: Vec<KmClassTree>,
    pub class_pool: ClassPool,
}

impl KmClassFilesBuilder {
    pub fn new(class_file_major_version: Option<i32>, timer: Timer) -> Self {
        Self { class_file_major_version, timer, external_class_wrappers: HashMap::new(), imported_classes: HashSet::new(), class_builders: vec![], class_trees: todo!("derive property at Kotlin line 68"), class_pool: todo!("derive property at Kotlin line 110") }
    }

    pub fn add_external_class_reference(&self, km_name: KmName, is_interface: bool, nested: Vec<JavaIdName>) -> Inferred { add_external_class_reference_with_nested_spec(km_name, is_interface, nested.todo!("translate CallExpression at Kotlin line 41")) }

    pub fn add_external_class_reference_with_nested_spec(&self, km_name: KmName, is_interface: bool, nested: Vec<Nested>) -> Inferred { self.external_class_wrappers.put(km_name, ExternalClassWrapper::new(km_name.as_java_binary_name, is_interface, nested)) }

    pub fn add_imported_class(&self, import: JavaName) -> Inferred { self.imported_classes.add(import) }

    pub fn add_builder(&self, builder: ClassBuilder) {
        self.class_builders.add(builder);
    }

    pub fn enum_class_builder(&self, km_name: KmName, values: Vec<String>, tier: i32) -> Inferred { EnumClassBuilder::new(km_name, values, tier)::todo!("translate CallExpression at Kotlin line 80") }

    pub fn data_class_builder(&self, km_name: KmName, tier: i32) -> Inferred { DataClassBuilder::new(km_name, tier)::todo!("translate CallExpression at Kotlin line 87") }

    pub fn custom_class_builder(&self, km_kind: ClassKind, km_name: KmName, annotations: HashSet<(KmAnnotation, bool)>, tier: i32) -> Inferred { CustomClassBuilder::new(km_kind, km_name, annotations, tier)::todo!("translate CallExpression at Kotlin line 96") }

    fn build_bytecode(&self, pool: ClassPool) -> Vec<CtClass> { build_ct_classes(pool, self.class_trees, self.external_class_wrappers.values, self.imported_classes, self.class_file_major_version, self.timer) }

    pub fn build_classfiles(&self, output_root: File) {
        self.class_pool = ClassPool::new(true);
        todo!("translate ForExpression at Kotlin line 115");
    }

    pub fn build_class_loader(&self) -> ClassLoader {
        self.class_pool = ClassPool::new(true);
        let ct_classes = build_bytecode(self.class_pool);
        return todo!("translate ObjectLiteralExpression at Kotlin line 127");
    }

    pub fn check_invariants(&self, check: FailureCollector, allowed_super_types: HashSet<KmName>) -> FailureCollector {
        let km_class_map = self.class_trees.flatten().todo!("translate CallExpression at Kotlin line 161");
        self.class_trees.todo!("translate CallExpression at Kotlin line 163");
        return check;
    }
}

pub struct KmClassFilesBuilder_Companion {
    pub empty_kmtypes: Inferred,
}

impl KmClassFilesBuilder_Companion {
    pub fn new() -> Self {
        Self { empty_kmtypes: vec![] }
    }
}
