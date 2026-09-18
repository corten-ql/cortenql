// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/select/SelectionSetTest.kt
use std::collections::{HashMap, HashSet};
use crate::internal_selection_set::internal_type;
use crate::composite_field::CompositeField;
use crate::type_::Type;
use crate::composite_output::CompositeOutput;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 17
pub struct SelectionSetTest {
    foo_type: Inferred,
    bar_type: Inferred,
    bar_field: Inferred,
    foo_field: Inferred,
}

impl SelectionSetTest {
    pub fn new() -> Self {
        Self { foo_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 22")), bar_type: Type::of_class(todo!("translate ClassLiteralExpression at Kotlin line 23")), bar_field: TestCompositeField::new("bar".to_owned(), self.foo_type, self.bar_type), foo_field: TestCompositeField::new("foo".to_owned(), self.bar_type, self.foo_type) }
    }

    pub fn empty(&self) {
        let ss = SelectionSet::empty(self.foo_type);
        assert_eq!(self.foo_type, ss.internal_type());
        assert!(ss.selected_field_coordinates().is_empty());
        assert_false(ss.contains(self.bar_field));
        assert_false(ss.requests_type(self.foo_type));
    }

    pub fn empty_selections_retain_field_types_through_navigation(&self) {
        let selections = SelectionSet::empty(self.foo_type);
        let bar_selections = selections.selection_set_for(self.bar_field);
        let nested_foo_selections = bar_selections.selection_set_for(self.foo_field);
        assert_eq!(self.bar_type, bar_selections.internal_type());
        assert!(bar_selections.selected_field_coordinates().is_empty());
        assert_false(bar_selections.contains(self.foo_field));
        assert_false(bar_selections.requests_type(self.bar_type));
        assert_eq!(self.foo_type, nested_foo_selections.internal_type());
        assert!(nested_foo_selections.selected_field_coordinates().is_empty());
        assert_false(nested_foo_selections.contains(self.bar_field));
        assert_false(nested_foo_selections.requests_type(self.foo_type));
    }

    pub fn no_selections(&self) {
        let ss = SelectionSet::no_selections;
        let type_ = ss.internal_type();
        let field = TestCompositeField::new("foo".to_owned(), type_, self.foo_type);
        assert!(ss.selected_field_coordinates().is_empty());
        assert_false(ss.contains(field));
        assert_false(ss.requests_type(type_));
        assert!(type_.name.starts_with("__".to_owned()));
        assert_eq!(todo!("translate ClassLiteralExpression at Kotlin line 63"), type_.kcls);
        todo!("translate CallExpression at Kotlin line 64");
    }

    pub fn custom_selections_cannot_impersonate_no_selections_through_equality(&self) {
        let selections = todo!("translate ObjectLiteralExpression at Kotlin line 69");
        let failure = todo!("translate CallExpression at Kotlin line 75");
        assert_eq!("Custom SelectionSet implementations used by the framework must implement InternalSelectionSet".to_owned(), failure.message);
    }
}

pub struct SelectionSetTest_Foo {

}

impl SelectionSetTest_Foo {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SelectionSetTest_Bar {

}

impl SelectionSetTest_Bar {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectionSetTest_TestCompositeField<T, R> {
    pub name: String,
    pub containing_type: Type<T>,
    pub type_: Type<R>,
}

impl<T, R> SelectionSetTest_TestCompositeField<T, R> {
    pub fn new(name: String, containing_type: Type<T>, type_: Type<R>) -> Self {
        Self { name, containing_type, type_ }
    }
}
