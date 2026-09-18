// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/select/SelectionSetFactoryImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::create_engine_selection_set_factory;
use vd_engine_api::tests::mocks::variables;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;
use crate::tests::execution_context_test_schema::ExecutionContextTestSchema;

// Kotlin line 16
pub struct SelectionSetFactoryImplTest {

}

impl SelectionSetFactoryImplTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn selections_on_simple(&self) {
        let empty_engine_selection_set = todo!("translate CallExpression at Kotlin line 20");
        let factory = SelectionSetFactoryImpl::new(todo!("translate CallExpression at Kotlin line 24"), GlobalIDCodecDefault);
        let ss = factory.selections_on(Foo::reflection, "id".to_owned(), HashMap::new());
        assert_same(empty_engine_selection_set, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 33")).engine_selection_set);
    }

    pub fn selections_on_normalizes_variables(&self) {
        let empty_engine_selection_set = todo!("translate CallExpression at Kotlin line 38");
        let variables = slot();
        let factory = SelectionSetFactoryImpl::new(todo!("translate CallExpression at Kotlin line 43"), GlobalIDCodecDefault);
        factory.selections_on(Foo::reflection, "id".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 51")));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 53")), variables.captured);
    }

    fn mk(&self) -> Inferred { SelectionSetFactoryImpl::new(create_engine_selection_set_factory(ExecutionContextTestSchema::schema), GlobalIDCodecDefault) }

    pub fn selections_on_no_variables(&self) {
        let factory = mk();
        let ss = factory.selections_on(Query::reflection, "__typename".to_owned(), HashMap::new());
        assert!(ss.contains(Query::fields::typename));
        let inner = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 67")).engine_selection_set;
        assert!(inner.variables().is_empty());
    }

    pub fn selections_on_variables(&self) {
        let factory = mk();
        let mut ss = factory.selections_on(Query::reflection, "__typename".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 74")));
        assert!(ss.contains(Query::fields::typename));
        let inner = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 76")).engine_selection_set;
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 77")), inner.variables());
    }

    pub fn selections_on_multiple_selection_sets_with_one_named_main(&self) {
        let factory = mk();
        let ss = factory.selections_on(Foo::reflection, todo!("translate StringTemplateExpression at Kotlin line 85").trim_indent(), HashMap::new());
        assert!(ss.contains(Foo::fields::id));
        assert!(ss.contains(Foo::fields::foo_self));
        assert!(ss.contains(Foo::fields::foo_id));
        let sub_selections = ss.selection_set_for(Foo::fields::foo_self);
        assert!(sub_selections.contains(Foo::fields::foo_id));
    }

    pub fn selections_on_skipped_fields_preserve_engine_emptiness(&self) {
        let factory = mk();
        let selection_set = factory.selections_on(Foo::reflection, "__typename @skip(if:true)".to_owned().trim_indent(), HashMap::new());
        let result = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 114")).engine_selection_set.is_transitively_empty();
        assert!(result);
    }

    pub fn selections_on_conditional_directives_that_don_t_depend_on_variable_are_evaluated_eagerly(&self) {
        let factory = mk();
        let selections_skip = factory.selections_on(Foo::reflection, "id fooSelf @skip(if: true) { fooId } fooId @include(if: false)".to_owned(), HashMap::new());
        assert!(selections_skip.contains(Foo::fields::id));
        assert_false(selections_skip.contains(Foo::fields::foo_self));
        assert_false(selections_skip.contains(Foo::fields::foo_id));
        let selections_include = factory.selections_on(Foo::reflection, "id fooSelf @include(if: true) { fooId } fooId @skip(if: false)".to_owned(), HashMap::new());
        assert!(selections_include.contains(Foo::fields::id));
        assert!(selections_include.contains(Foo::fields::foo_self));
        assert!(selections_include.contains(Foo::fields::foo_id));
    }

    pub fn selections_on_conditional_directives_that_depend_on_available_variables_can_be_evaluated(&self) {
        let factory = mk();
        let selections_skip_true = factory.selections_on(Foo::reflection, format!("id fooSelf @skip(if: \{}) { fooId }", skip_it), map_of(todo!("translate BinaryExpression at Kotlin line 150")));
        assert!(selections_skip_true.contains(Foo::fields::id));
        assert_false(selections_skip_true.contains(Foo::fields::foo_self));
        let selections_skip_false = factory.selections_on(Foo::reflection, format!("id fooSelf @skip(if: \{}) { fooId }", skip_it), map_of(todo!("translate BinaryExpression at Kotlin line 159")));
        assert!(selections_skip_false.contains(Foo::fields::id));
        assert!(selections_skip_false.contains(Foo::fields::foo_self));
        let selections_include_true = factory.selections_on(Foo::reflection, format!("id fooSelf @include(if: \{}) { fooId }", include_it), map_of(todo!("translate BinaryExpression at Kotlin line 168")));
        assert!(selections_include_true.contains(Foo::fields::id));
        assert!(selections_include_true.contains(Foo::fields::foo_self));
        let selections_include_false = factory.selections_on(Foo::reflection, format!("id fooSelf @include(if: \{}) { fooId }", include_it), map_of(todo!("translate BinaryExpression at Kotlin line 177")));
        assert!(selections_include_false.contains(Foo::fields::id));
        assert_false(selections_include_false.contains(Foo::fields::foo_self));
    }

    pub fn selections_on_variable_with_no_value_in_variables_map_keeps_selection(&self) {
        let factory = mk();
        let ss = factory.selections_on(Foo::reflection, format!("id fooSelf @skip(if: \{}) { fooId }", undefined_variable), HashMap::new());
        assert!(ss.contains(Foo::fields::id));
        assert!(ss.contains(Foo::fields::foo_self));
        let inner = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 196")).engine_selection_set;
        assert!(inner.variables().is_empty());
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionSetFactoryImplTest_TestStatus {
    ACTIVE
}
