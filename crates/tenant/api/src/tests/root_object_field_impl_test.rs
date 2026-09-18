// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/reflect/RootObjectFieldImplTest.kt
use std::collections::{HashMap, HashSet};
use crate::root_object_field_impl::RootObjectFieldImpl;
use crate::arguments::Arguments;
use crate::grt::GRT;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 14
pub struct RootObjectFieldImplTest {
    foo: Inferred,
    bar: Inferred,
}

impl RootObjectFieldImplTest {
    pub fn new() -> Self {
        Self { foo: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 17")), bar: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 21")) }
    }

    pub fn properties_are_set_correctly(&self) {
        let f = RootObjectFieldImpl::new("field".to_owned(), self.foo, self.bar, vec!["field".to_owned()]);
        assert_eq!("field".to_owned(), f.name);
        assert_eq!(self.foo, f.containing_type);
        assert_eq!(self.bar, f.type_);
        assert_eq!(vec!["field".to_owned()], f.path_from_query_root);
    }

    pub fn is_a_subtype_of_composite_field(&self) {
        let f: CompositeField<Foo, Bar> = RootObjectFieldImpl::new("field".to_owned(), self.foo, self.bar, vec!["field".to_owned()]);
        assert_eq!("field".to_owned(), f.name);
    }

    pub fn is_a_subtype_of_root_object_field(&self) {
        let f: RootObjectField<Foo, Bar, NoArguments> = RootObjectFieldImpl::new("field".to_owned(), self.foo, self.bar, vec!["field".to_owned()]);
        assert_eq!("field".to_owned(), f.name);
    }

    pub fn root_field_path_with_nested_namespace_path(&self) {
        let f = RootObjectFieldImpl::new("create".to_owned(), self.foo, self.bar, vec!["_factories".to_owned(), "products".to_owned(), "create".to_owned()]);
        assert_eq!(vec!["_factories".to_owned(), "products".to_owned(), "create".to_owned()], f.path_from_query_root);
    }

    pub fn rejects_empty_root_field_path(&self) {
        todo!("translate CallExpression at Kotlin line 52");
    }

    pub fn rejects_root_field_path_whose_last_element_does_not_match_name(&self) {
        todo!("translate CallExpression at Kotlin line 59");
    }
}

pub struct RootObjectFieldImplTest_Foo {

}

impl RootObjectFieldImplTest_Foo {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct RootObjectFieldImplTest_Bar {

}

impl RootObjectFieldImplTest_Bar {
    pub fn new() -> Self {
        Self {  }
    }
}
