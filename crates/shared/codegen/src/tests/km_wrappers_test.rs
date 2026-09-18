// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/ct/KmWrappersTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct KmClassTreeTest {

}

impl KmClassTreeTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn wrapper(&self, name: String) -> KmClassWrapper { KmClassWrapper::new(KmClass::new()::todo!("translate CallExpression at Kotlin line 16")) }

    fn tree(&self, name: String, children: Box<dyn Fn(Inferred) -> Inferred>) -> KmClassTree { KmClassTree::new(wrapper(name), children()) }

    fn label(&self, tree: KmClassTree, other: Option<KmClassTree>) -> String { tree.cls.km_class.name + ":".to_owned() + (todo!("translate SafeQualifiedExpression at Kotlin line 27").unwrap_or_else(|| "null".to_owned())) }

    pub fn flatten(&self) {
        tree("a".to_owned()).todo!("translate CallExpression at Kotlin line 32");
        todo!("translate CallExpression at Kotlin line 37").todo!("translate CallExpression at Kotlin line 43");
        todo!("translate CallExpression at Kotlin line 49").todo!("translate CallExpression at Kotlin line 55");
        todo!("translate CallExpression at Kotlin line 61").todo!("translate CallExpression at Kotlin line 70");
    }

    pub fn map_with_outer(&self) {
        assert_eq!(vec!["a:null".to_owned()], tree("a".to_owned()).map_with_outer(todo!("translate CallableReferenceExpression at Kotlin line 79")));
        todo!("translate CallExpression at Kotlin line 82").todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn iterable_km_class_tree_flatten(&self) {
        assert!(vec![].flatten().is_empty());
        vec![todo!("translate CallExpression at Kotlin line 106"), todo!("translate CallExpression at Kotlin line 107")].todo!("translate CallExpression at Kotlin line 108");
    }

    pub fn iterable_km_class_tree_map_with_outer(&self) {
        vec![todo!("translate CallExpression at Kotlin line 120"), todo!("translate CallExpression at Kotlin line 121")].todo!("translate CallExpression at Kotlin line 122");
    }

    pub fn km_function_wrapper_throws_on_non_final_bridged_functions(&self) {
        Modality::values()::todo!("translate CallExpression at Kotlin line 134");
    }
}
