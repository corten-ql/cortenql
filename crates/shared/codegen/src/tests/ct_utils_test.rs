// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/ct/CtUtilsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct CtUtilsTest {
    cp: Inferred,
    root: Inferred,
    a: Inferred,
    aa: Inferred,
    ab: Inferred,
    b: Inferred,
}

impl CtUtilsTest {
    pub fn new() -> Self {
        Self { cp: ClassPool::new(true), root: self.cp.make_class("Root".to_owned()), a: self.root.make_nested_class_fixed("A".to_owned(), 0), aa: self.a.make_nested_class_fixed("AA".to_owned(), 0), ab: self.a.make_nested_class_fixed("AB".to_owned(), 0), b: self.root.make_nested_class_fixed("B".to_owned(), 0) }
    }

    pub fn ct_class_inner_classes_attribute(&self) {
        ClassPool::new(true)::make_class("Subject".to_owned())::todo!("translate CallExpression at Kotlin line 19");
        ClassPool::new(true)::make_class("Subject".to_owned())::todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn ct_class_nest_edges(&self) {
        assert_eq!(vec![NestEdge::new(self.a, self.root, "A".to_owned(), 25), NestEdge::new(self.b, self.root, "B".to_owned(), 25)], self.root.nest_edges);
        assert_eq!(vec![NestEdge::new(self.a, self.root, "A".to_owned(), 25), NestEdge::new(self.aa, self.a, "AA".to_owned(), 25), NestEdge::new(self.ab, self.a, "AB".to_owned(), 25)], self.a.nest_edges);
    }

    pub fn ct_class_nesting_edge(&self) {
        assert_null(self.root.nesting_edge);
        assert_eq!(NestEdge::new(self.a, self.root, "A".to_owned(), 25), self.a.nesting_edge);
        assert_eq!(NestEdge::new(self.aa, self.a, "AA".to_owned(), 25), self.aa.nesting_edge);
    }

    pub fn ct_class_nested_edges(&self) {
        assert_eq!(vec![NestEdge::new(self.a, self.root, "A".to_owned(), 25), NestEdge::new(self.b, self.root, "B".to_owned(), 25)], self.root.nested_edges);
        assert_eq!(vec![NestEdge::new(self.aa, self.a, "AA".to_owned(), 25), NestEdge::new(self.ab, self.a, "AB".to_owned(), 25)], self.a.nested_edges);
        assert_eq!(vec![], self.aa.nested_edges);
        assert_eq!(vec![], self.ab.nested_edges);
        assert_eq!(vec![], self.b.nested_edges);
    }

    pub fn nest_edge_write(&self) {
        let pool = ClassPool::new(true);
        let nesting = pool.make_class("pkg.Outer".to_owned());
        let nested = pool.make_class("pkg.Inner".to_owned());
        let edge = NestEdge::new(nested, nesting, "Inner".to_owned(), 25);
        let ica = InnerClassesAttribute::new(nesting.class_file.const_pool);
        assert_eq!(0, ica.table_length());
        edge.write(ica);
        assert_eq!(1, ica.table_length());
        assert_eq!(nesting.name, ica.outer_class(0));
        assert_eq!(nested.name, ica.inner_class(0));
        assert_eq!("Inner".to_owned(), ica.inner_name(0));
        assert_eq!(25, ica.access_flags(0));
    }
}
