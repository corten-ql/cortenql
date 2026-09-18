// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/constraints/ConstraintsTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_schema;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 21
pub struct ConstraintsTest {
    schema: String,
    foo: Inferred,
    bar: Inferred,
    value: Inferred,
    var_ref: Inferred,
}

impl ConstraintsTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 22").trim_indent().as_schema, foo: self.schema.get_object_type("Foo".to_owned()), bar: self.schema.get_object_type("Bar".to_owned()), value: todo!("derive property at Kotlin line 421"), var_ref: todo!("derive property at Kotlin line 422") }
    }

    pub fn unconstrained_is_collect_for_empty_ctx(&self) {
        assert_eq!(Resolution::collect, Constraints::unconstrained::solve(Constraints::ctx::empty));
    }

    pub fn drop_is_drop_for_empty_ctx(&self) {
        assert_eq!(Resolution::drop, Constraints::drop::solve(Constraints::ctx::empty));
    }

    pub fn drop_with_directives_is_drop(&self) {
        assert_eq!(Constraints::drop, Constraints::drop::with_directive(skip(false.value)));
    }

    pub fn drop_narrow_types_is_drop(&self) {
        assert_eq!(Constraints::drop, Constraints::drop::narrow_types(MaskedSet::new(vec![self.foo])));
    }

    pub fn create_from_skip_true_is_drop(&self) {
        assert_eq!(Constraints::drop, mk(skip(true.value)));
    }

    pub fn create_from_include_false_is_drop(&self) {
        assert_eq!(Constraints::drop, mk(include(false.value)));
    }

    pub fn create_from_skips_and_includes_with_same_var_ref_is_drop(&self) {
        assert_eq!(Constraints::drop, mk(skip("var".to_owned().var_ref), include("var".to_owned().var_ref)));
    }

    pub fn solve_directives_with_unknown_variable_value_is_unsolved(&self) {
        assert_eq!(Resolution::unsolved, mk(skip("var".to_owned().var_ref)).solve(Constraints::ctx::empty));
    }

    pub fn solve_directives_with_known_variable_values(&self) {
        let mut true_var_ctx = Constraints::ctx::empty::copy(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 81"))));
        let mut false_var_ctx = Constraints::ctx::empty::copy(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 82"))));
        assert_eq!(Resolution::drop, mk(skip("var".to_owned().var_ref)).solve(true_var_ctx));
        assert_eq!(Resolution::collect, mk(skip("var".to_owned().var_ref)).solve(false_var_ctx));
        assert_eq!(Resolution::drop, mk(include("var".to_owned().var_ref)).solve(false_var_ctx));
        assert_eq!(Resolution::collect, mk(include("var".to_owned().var_ref)).solve(true_var_ctx));
    }

    pub fn with_directives_returns_drop_for_droppable_directives(&self) {
        assert_eq!(Constraints::drop, Constraints::unconstrained::with_directive(skip(true.value)));
        assert_eq!(Constraints::drop, Constraints::unconstrained::with_directive(include(false.value)));
        assert_eq!(Constraints::drop, Constraints::unconstrained::with_directive(skip("var".to_owned().var_ref))::with_directive(include("var".to_owned().var_ref)));
    }

    pub fn is_conditional_directive_only_matches_skip_and_include_constraints(&self) {
        assert!(Constraints::is_conditional_directive(skip("skip".to_owned().var_ref)));
        assert!(Constraints::is_conditional_directive(include("include".to_owned().var_ref)));
        assert_false(Constraints::is_conditional_directive(custom_directive("notConditional".to_owned(), "ignored".to_owned().var_ref)));
    }

    pub fn conditional_directive_variable_name_returns_variable_names_from_skip_and_include_constraints(&self) {
        assert_eq!("skip".to_owned(), Constraints::conditional_directive_variable_name(skip("skip".to_owned().var_ref)));
        assert_eq!("include".to_owned(), Constraints::conditional_directive_variable_name(include("include".to_owned().var_ref)));
        assert_null(Constraints::conditional_directive_variable_name(include(true.value)));
        assert_null(Constraints::conditional_directive_variable_name(custom_directive("notConditional".to_owned(), "ignored".to_owned().var_ref)));
    }

    pub fn narrow_types_returns_drop_for_unsatisfiable_narrowings(&self) {
        assert_eq!(Constraints::drop, Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.foo]))::narrow_types(MaskedSet::new(vec![self.bar])));
    }

    pub fn narrow_types_returns_same_instance_for_same_instance_of_types(&self) {
        let possible_types = MaskedSet::new(vec![self.foo]);
        let c1 = Constraints::unconstrained::narrow_types(possible_types);
        let c2 = c1.narrow_types(possible_types);
        assert_same(c1, c2);
    }

    pub fn collect_when_ctx_type_in_possible_types(&self) {
        let ctx = Constraints::ctx::empty::copy(MaskedSet::new(set_of(self.foo)));
        assert_eq!(Resolution::collect, Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.bar, self.foo]))::solve(ctx));
    }

    pub fn drop_when_ctx_type_in_possible_types(&self) {
        let ctx = Constraints::ctx::empty::copy(MaskedSet::new(set_of(self.foo)));
        assert_eq!(Resolution::drop, Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.bar]))::solve(ctx));
    }

    pub fn create_returns_unconstrained_where_possible(&self) {
        assert_eq!(Constraints::unconstrained, Constraints::new(vec![], None));
    }

    pub fn resolution_is_drop_true_for_drop(&self) {
        assert!(Resolution::drop::is_drop);
    }

    pub fn resolution_is_drop_false_for_collect(&self) {
        assert_false(Resolution::collect::is_drop);
    }

    pub fn resolution_is_drop_false_for_unsolved(&self) {
        assert_false(Resolution::unsolved::is_drop);
    }

    pub fn clear_types_on_unconstrained_returns_unconstrained(&self) {
        assert_same(Constraints::unconstrained, Constraints::unconstrained::clear_types());
    }

    pub fn clear_types_on_drop_returns_drop(&self) {
        assert_same(Constraints::drop, Constraints::drop::clear_types());
    }

    pub fn clear_types_removes_type_constraints(&self) {
        let constrained = Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.foo]));
        let bar_ctx = Constraints::Ctx::new(None, MaskedSet::new(set_of(self.bar)));
        assert_eq!(Resolution::drop, constrained.solve(bar_ctx));
        assert_eq!(Resolution::collect, constrained.clear_types().solve(bar_ctx));
    }

    pub fn clear_types_preserves_directive_constraints(&self) {
        let mut constrained = Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.foo]))::with_directive(skip("var".to_owned().var_ref));
        let cleared = constrained.clear_types();
        assert_eq!(Resolution::unsolved, cleared.solve(Constraints::ctx::empty));
        let bar_ctx = Constraints::Ctx::new(None, MaskedSet::new(set_of(self.bar)));
        assert_eq!(Resolution::unsolved, cleared.solve(bar_ctx));
    }

    pub fn ctx_empty_has_null_parent_types(&self) {
        assert_null(Constraints::ctx::empty::parent_types);
    }

    pub fn null_parent_types_solves_as_collect_for_type_constrained_constraints(&self) {
        let constrained = Constraints::unconstrained::narrow_types(MaskedSet::new(vec![self.foo]));
        assert_eq!(Resolution::collect, constrained.solve(Constraints::Ctx::new(None, None)));
    }

    pub fn narrow_to_impls_narrows_to_possible_object_types_of_interface(&self) {
        let interface_schema = todo!("translate StringTemplateExpression at Kotlin line 247").trim_indent().as_schema;
        let viaduct_schema = EngineSchema::new(interface_schema);
        let animal_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 254");
        let dog = interface_schema.get_object_type("Dog".to_owned());
        let cat = interface_schema.get_object_type("Cat".to_owned());
        let constrained = Constraints::unconstrained::narrow_to_impls(animal_type, viaduct_schema);
        assert_eq!(Resolution::collect, constrained.solve(Constraints::Ctx::new(None, MaskedSet::new(set_of(Dog)))));
        assert_eq!(Resolution::collect, constrained.solve(Constraints::Ctx::new(None, MaskedSet::new(set_of(Cat)))));
    }

    pub fn narrow_to_impls_on_drop_stays_drop(&self) {
        let interface_schema = todo!("translate StringTemplateExpression at Kotlin line 266").trim_indent().as_schema;
        let viaduct_schema = EngineSchema::new(interface_schema);
        let node_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 272");
        assert_same(Constraints::drop, Constraints::drop::narrow_to_impls(node_type, viaduct_schema));
    }

    pub fn and_drop_is_always_drop(&self) {
        assert_same(Constraints::drop, todo!("translate BinaryExpression at Kotlin line 279"));
        assert_same(Constraints::drop, todo!("translate BinaryExpression at Kotlin line 280"));
        assert_same(Constraints::drop, todo!("translate BinaryExpression at Kotlin line 281"));
    }

    pub fn and_solve(&self) {
        let mut constrained = todo!("translate BinaryExpression at Kotlin line 286");
        assert_eq!(Resolution::collect, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 294"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::drop, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 303"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::drop, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 312"))), MaskedSet::new(set_of(self.bar)))));
        assert_eq!(Resolution::unsolved, constrained.solve(Constraints::Ctx::new(None, MaskedSet::new(set_of(self.foo)))));
    }

    pub fn and_narrow_types(&self) {
        let mut constrained = todo!("translate BinaryExpression at Kotlin line 325");
        let narrowed = constrained.narrow_types(MaskedSet::new(vec![self.foo]));
        assert_eq!(Resolution::collect, narrowed.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 335"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::drop, narrowed.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 344"))), MaskedSet::new(set_of(self.bar)))));
    }

    pub fn and_clear_types(&self) {
        let mut constrained = todo!("translate BinaryExpression at Kotlin line 353");
        let cleared = constrained.clear_types();
        assert_eq!(Resolution::collect, cleared.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 365"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::collect, cleared.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 374"))), MaskedSet::new(set_of(self.bar)))));
        assert_eq!(Resolution::unsolved, cleared.solve(Constraints::Ctx::new(None, MaskedSet::new(set_of(self.foo)))));
    }

    pub fn and_with_directive(&self) {
        let mut constrained = (todo!("translate BinaryExpression at Kotlin line 388")).with_directive(skip("var".to_owned().var_ref));
        assert_eq!(Resolution::collect, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 396"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::drop, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 405"))), MaskedSet::new(set_of(self.foo)))));
        assert_eq!(Resolution::drop, constrained.solve(Constraints::Ctx::new(CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 414"))), MaskedSet::new(set_of(self.bar)))));
    }

    fn skip(&self, value: Value<KotlinAny>) -> Directive { mk_dir("skip".to_owned(), value) }

    fn include(&self, value: Value<KotlinAny>) -> Directive { mk_dir("include".to_owned(), value) }

    fn custom_directive(&self, name: String, value: Value<KotlinAny>) -> Directive { Directive::new_directive()::name(name)::argument(Argument::new("value".to_owned(), value))::build() }

    fn mk_dir(&self, name: String, if_value: Value<KotlinAny>) -> Directive { Directive::new_directive()::name(name)::argument(Argument::new("if".to_owned(), if_value))::build() }

    fn mk(&self, directives: Directive) -> Constraints { Constraints::new(directives.to_list(), None) }
}
