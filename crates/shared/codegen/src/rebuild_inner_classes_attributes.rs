// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/RebuildInnerClassesAttributes.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::DEFAULT_IMPLS;
use crate::names::JavaBinaryName;
use crate::names::KmName;

// Kotlin line 10
pub fn rebuild_inner_classes_attribute(pool: ClassPool, results: HashMap<KmName, (KmClassWrapper, CtClass)>) -> Inferred { InnerClassesAttributeRebuilder::new(pool, results)::rebuild_all() }

// Kotlin line 31
pub struct InnerClassesAttributeRebuilder {
    pool: ClassPool,
    results: HashMap<KmName, (KmClassWrapper, CtClass)>,
    seen: Inferred,
    default_impls: Option<NestEdge>,
    ct_class: Option<CtClass>,
    is_generated: bool,
    is_generated: bool,
    maybe_as_km_name: Option<KmName>,
    class_wrapper: Option<KmClassWrapper>,
}

impl InnerClassesAttributeRebuilder {
    pub fn new(pool: ClassPool, results: HashMap<KmName, (KmClassWrapper, CtClass)>) -> Self {
        Self { pool, results, seen: HashSet::new(), default_impls: todo!("derive property at Kotlin line 123"), ct_class: todo!("derive property at Kotlin line 131"), is_generated: todo!("derive property at Kotlin line 133"), is_generated: todo!("derive property at Kotlin line 136"), maybe_as_km_name: todo!("derive property at Kotlin line 138"), class_wrapper: todo!("derive property at Kotlin line 141") }
    }

    pub fn rebuild_all(&self) {
        self.results.todo!("translate CallExpression at Kotlin line 39");
    }

    fn rebuild(&self, name: JavaBinaryName) {
        if self.seen.contains(name) { return };
        self.seen.add(name);
        if !name.is_generated { return };
        let cls = name.ct_class.unwrap_or_else(|| return);
        let edges = HashSet::new();
        cls.refs.todo!("translate CallExpression at Kotlin line 63");
        todo!("translate SafeQualifiedExpression at Kotlin line 71");
        build_edges(edges, cls.nesting_edge, true);
        if edges.is_not_empty() {
            let ica = InnerClassesAttribute::new(cls.class_file.const_pool);
            edges.todo!("translate CallExpression at Kotlin line 82");
            cls.class_file.add_attribute(ica);
        };
    }

    fn build_edges(&self, acc: HashSet<NestEdge>, edge: Option<NestEdge>, include_supers: bool) {
        if edge != None && !acc.contains(edge) {
            acc.add(edge);
            todo!("translate SafeQualifiedExpression at Kotlin line 100");
            todo!("translate SafeQualifiedExpression at Kotlin line 110");
            build_edges(acc, edge.nesting.nesting_edge, include_supers);
        };
    }
}
