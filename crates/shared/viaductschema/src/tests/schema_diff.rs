// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/test/SchemaDiff.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 6
pub struct SchemaDiff {
    expected: ViaductSchema,
    actual: ViaductSchema,
    checker: FailureCollector,
    include_introspective_types: bool,
    compare_source_locations: bool,
    compare_extension_structure: bool,
    compare_repeated_query_scope_directives: bool,
    done: bool,
}

impl SchemaDiff {
    pub fn new(expected: ViaductSchema, actual: ViaductSchema, checker: FailureCollector, include_introspective_types: bool, compare_source_locations: bool, compare_extension_structure: bool, compare_repeated_query_scope_directives: bool) -> Self {
        Self { expected, actual, checker, include_introspective_types, compare_source_locations, compare_extension_structure, compare_repeated_query_scope_directives, done: false }
    }

    pub fn diff(&self) -> FailureCollector {
        if !self.done {
            visit(self.expected.types.values.todo!("translate CallExpression at Kotlin line 21"), self.actual.types.values.todo!("translate CallExpression at Kotlin line 22"), "TYPE".to_owned());
            visit_directives(self.expected.directives.entries, self.actual.directives.entries);
            self.done = true;
        };
        return self.checker;
    }

    fn visit(&self, expected_defs: Vec<Def>, actual_defs: Vec<Def>, kind: String) {
        same_names(expected_defs, actual_defs, kind, todo!("translate CallableReferenceExpression at Kotlin line 41")).todo!("translate CallExpression at Kotlin line 42");
    }

    fn same_names<T>(&self, expected: Vec<T>, actual: Vec<T>, kind: String, namer: Box<dyn Fn(T) -> String>) -> Vec<(T, T)> {
        let expected_names = expected.todo!("translate CallExpression at Kotlin line 51");
        let actual_names = actual.todo!("translate CallExpression at Kotlin line 52");
        self.checker.contains_exactly_elements_in(expected_names, actual_names, format!("SAME_{}_NAMES", kind));
        let agreed_names = expected_names.intersect(actual_names);
        return agreed_names.todo!("translate CallExpression at Kotlin line 55");
    }

    fn visit_applied_directive(&self, expected_dir: AppliedDirective<KotlinAny>, actual_dir: AppliedDirective<KotlinAny>) {
        same_names(expected_dir.arguments.entries, actual_dir.arguments.entries, "ARG".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 68")).todo!("translate CallExpression at Kotlin line 69");
    }

    fn visit_directives(&self, expected_directives: Vec<Entry<String, Directive>>, actual_directives: Vec<Entry<String, Directive>>) {
        same_names(expected_directives.todo!("translate CallExpression at Kotlin line 81"), actual_directives.todo!("translate CallExpression at Kotlin line 82"), "DIRECTIVE".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 84")).todo!("translate CallExpression at Kotlin line 85");
    }

    fn visit(&self, expected_def: Def, actual_def: Def) {
        todo!("translate TryExpression at Kotlin line 96");
    }

    fn same_applied_directive_names(&self, expected_def: Def, actual_def: Def, kind: String) -> Vec<(AppliedDirective<KotlinAny>, AppliedDirective<KotlinAny>)> {
        let expected_directives = applied_directives_for_comparison(expected_def);
        let actual_directives = applied_directives_for_comparison(actual_def);
        return same_names(expected_directives, actual_directives, kind, todo!("translate CallableReferenceExpression at Kotlin line 244"));
    }

    fn applied_directives_for_comparison(&self, def: Def) -> Vec<AppliedDirective<KotlinAny>> { if !self.compare_repeated_query_scope_directives && def.name == "Query".to_owned() {
        def.applied_directives.todo!("translate CallExpression at Kotlin line 250");
    } else {
        def.applied_directives.to_list();
    } }

    pub fn are_values_equal(&self, expected_value: Option<Literal>, actual_value: Option<Literal>, type_: Option<TypeExpr<KotlinAny>>) -> bool {
        if expected_value == None && actual_value == None { return true };
        if expected_value == None || actual_value == None { return false };
        if type_ != None && todo!("translate IsExpression at Kotlin line 265") && todo!("translate IsExpression at Kotlin line 265") {
            if expected_value.len() != actual_value.len() { return false };
            let element_type = type_.unwrap_list();
            return expected_value.zip(actual_value).todo!("translate CallExpression at Kotlin line 268");
        };
        if type_ != None && !type_.is_list {
            let base_type = type_.base_type_def;
            if todo!("translate IsExpression at Kotlin line 277") && todo!("translate BinaryExpression at Kotlin line 277") {
                let expected_integral = extract_integral_value(expected_value);
                let actual_integral = extract_integral_value(actual_value);
                return expected_integral == actual_integral;
            };
        };
        return expected_value == actual_value;
    }

    fn extract_integral_value(&self, value: Option<Literal>) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 289") }

    fn has_same_kind(&self, expected_def: Def, actual_def: Def, msg: String) -> bool { todo!("translate WhenExpression at Kotlin line 309") }
}

pub struct SchemaDiff_Companion {

}

impl SchemaDiff_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn cvt<T, R>(&self, exp: T, act: Option<KotlinAny>, body: Box<dyn Fn(T, T) -> R>) -> R { body.invoke(exp, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 351")) }
}
