// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/ctdiff/ClassDiff.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 9
pub fn acc_bridge() -> Inferred { 0x0040 }

// Kotlin line 12
pub struct ClassDiff {
    pub expected_pkg: String,
    pub actual_pkg: String,
    pub diffs: FailureCollector,
    class_finder: ClassFinder,
    pub elements_tested: i32,
    km_metadata_diff: Inferred,
    expected_pkg_sig: Inferred,
    actual_pkg_sig: Inferred,
    package_normalized: String,
}

impl ClassDiff {
    pub fn new(expected_pkg: String, actual_pkg: String, diffs: FailureCollector, class_finder: ClassFinder) -> Self {
        Self { expected_pkg, actual_pkg, diffs, class_finder, elements_tested: 0, km_metadata_diff: KmMetadataDiff::new(expected_pkg, actual_pkg, diffs), expected_pkg_sig: expected_pkg.replace('.', '/'), actual_pkg_sig: actual_pkg.replace('.', '/'), package_normalized: todo!("derive property at Kotlin line 343") }
    }

    fn kind_check(&self, expected: Class<KotlinAny>, actual: Class<KotlinAny>, kind: String, pred: Box<dyn Fn(Class<KotlinAny>) -> bool>) {
        if pred(expected) || pred(actual) {
            todo!("map exception to Result at Kotlin line 68");
        };
    }

    pub fn compare(&self, expected: Class<KotlinAny>, actual: Class<KotlinAny>) { self.diffs.todo!("translate CallExpression at Kotlin line 85") }

    fn compare_elements<T>(&self, expected: Vec<T>, actual: Vec<T>, el_name: String, factory: Box<dyn Fn(T) -> Element<T>>) {
        let exp_sorted = expected.todo!("translate CallExpression at Kotlin line 196").todo!("translate CallExpression at Kotlin line 196");
        let exp_ids = exp_sorted.todo!("translate CallExpression at Kotlin line 197");
        let act_sorted = actual.todo!("translate CallExpression at Kotlin line 198").todo!("translate CallExpression at Kotlin line 198");
        let act_ids = act_sorted.todo!("translate CallExpression at Kotlin line 199");
        self.diffs.contains_exactly_elements_in(exp_ids, act_ids, format!("CLASS_{}S_AGREE", el_name));
        let exp_filtered = exp_sorted.todo!("translate CallExpression at Kotlin line 201");
        let act_filtered = act_sorted.todo!("translate CallExpression at Kotlin line 202");
        if !self.diffs.contains_exactly_elements_in(exp_filtered.todo!("translate CallExpression at Kotlin line 204"), act_filtered.todo!("translate CallExpression at Kotlin line 205"), format!("{}_SHOULD_NOT_HAPPEN", el_name)) {
            return;
        };
        todo!("translate ForExpression at Kotlin line 211");
    }

    fn compare_method_infos(&self, expected: Vec<MethodInfo>, actual: Vec<MethodInfo>, el_name: String) {
        let exp_sorted = expected.todo!("translate CallExpression at Kotlin line 239");
        let exp_ids = exp_sorted.todo!("translate CallExpression at Kotlin line 240");
        let act_sorted = actual.todo!("translate CallExpression at Kotlin line 241");
        let act_ids = act_sorted.todo!("translate CallExpression at Kotlin line 242");
        self.diffs.contains_exactly_elements_in(exp_ids, act_ids, format!("CLASS_{}S_AGREE", el_name));
        let exp_filtered = exp_sorted.todo!("translate CallExpression at Kotlin line 246");
        let act_filtered = act_sorted.todo!("translate CallExpression at Kotlin line 247");
        if !self.diffs.contains_exactly_elements_in(exp_filtered.todo!("translate CallExpression at Kotlin line 250"), act_filtered.todo!("translate CallExpression at Kotlin line 251"), format!("{}_SHOULD_NOT_HAPPEN", el_name)) {
            return;
        };
        todo!("translate ForExpression at Kotlin line 258");
    }

    fn without_compiler_bridge_flag(&self, actual_modifiers: i32) -> i32 { if todo!("translate BinaryExpression at Kotlin line 276") == 0 { todo!("translate BinaryExpression at Kotlin line 276") } else { self } }

    fn compare_constructor_infos(&self, expected: Vec<ConstructorInfo>, actual: Vec<ConstructorInfo>, el_name: String) {
        let exp_sorted = expected.todo!("translate CallExpression at Kotlin line 287");
        let exp_ids = exp_sorted.todo!("translate CallExpression at Kotlin line 288");
        let act_sorted = actual.todo!("translate CallExpression at Kotlin line 289");
        let act_ids = act_sorted.todo!("translate CallExpression at Kotlin line 290");
        self.diffs.contains_exactly_elements_in(exp_ids, act_ids, format!("CLASS_{}S_AGREE", el_name));
        let exp_filtered = exp_sorted.todo!("translate CallExpression at Kotlin line 294");
        let act_filtered = act_sorted.todo!("translate CallExpression at Kotlin line 295");
        if !self.diffs.contains_exactly_elements_in(exp_filtered.todo!("translate CallExpression at Kotlin line 298"), act_filtered.todo!("translate CallExpression at Kotlin line 299"), format!("{}_SHOULD_NOT_HAPPEN", el_name)) {
            return;
        };
        todo!("translate ForExpression at Kotlin line 306");
    }

    fn without_synthetic_enum_entries(&self, cls: Class<KotlinAny>) -> Vec<MethodInfo> { if cls.is_enum { todo!("translate CallExpression at Kotlin line 324") } else { self } }

    fn type_names_are_equal(&self, expected: Type, actual: Type, msg: String) {
        let exp_type_name = expected.type_name.package_normalized;
        self.is_equal_to(exp_type_name, actual.type_name, msg);
    }

    fn modifiers_are_same(&self, expected_modifiers: i32, actual_modifiers: i32, msg: String) {
        self.is_equal_to(Modifier::to_string(expected_modifiers), Modifier::to_string(actual_modifiers), msg);
    }
}

pub trait ClassDiff_Element<T> {
    fn self_(&self) -> T;
    fn identifier(&self) -> String;
    fn modifiers(&self) -> i32;
    fn annotations(&self) -> Vec<String>;
    fn el_specific_comparisons(&self, actual_el: Element<T>);
}

// Kotlin line 348
pub fn fields_to_compare() -> Inferred { todo!("property initialization at Kotlin line 348") }

// Kotlin line 357
pub fn methods_to_compare() -> Inferred { todo!("property initialization at Kotlin line 357") }
