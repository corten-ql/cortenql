// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/AbstractClassfileDiffTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::km_class_files_builder::KmClassFilesBuilder;
use vd_shared_codegen::class_diff::ClassDiff;
use vd_shared_codegen::class_finder::ClassFinder;
use vd_shared_codegen::javassist_class_finder::JavassistClassFinder;
use vd_shared_codegen::class_finder::MethodInfo;
use vd_shared_codegen::names::JavaIdName;
use vd_shared_codegen::common_utils::Km;
use vd_shared_codegen::names::KmName;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use vd_shared_viaductschema::tests::utils_062e958d::load_graph_ql_schema;
use vd_shared_invariants::failure_collector::FailureCollector;
use crate::base_type_mapper::BaseTypeMapper;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::config::cfg;

// Kotlin line 47
pub struct AbstractClassfileDiffTest {
    pub args: Args,
}

impl AbstractClassfileDiffTest {
    pub fn new(args: Args) -> Self {
        Self { args }
    }

    pub fn class_file_diff_tester(&self) {
        let diffs = compare_all();
        if !diffs.is_empty {
            let result = StringBuilder::new("Violations found:\n".to_owned());
            diffs.to_multiline_string(result);
            result.append(todo!("translate StringTemplateExpression at Kotlin line 55"));
            todo!("map exception to Result at Kotlin line 56");
        };
    }

    pub fn compare_all(&self) -> FailureCollector {
        self.args.classes.todo!("translate CallExpression at Kotlin line 61");
        return self.args.class_diff.diffs;
    }
}

// Kotlin line 68
#[derive(Debug, Clone, PartialEq)]
pub struct Elements<T> {
    pub expected: T,
    pub actual: T,
    pub def: Option<TypeDef>,
}

impl<T> Elements<T> {
    pub fn new(expected: T, actual: T, def: Option<TypeDef>) -> Self {
        Self { expected, actual, def }
    }

    pub fn map<U>(&self, fn_: Box<dyn Fn(T) -> U>) -> Elements<U> { Elements::new(fn_(self.expected), fn_(self.actual), self.def) }
}

// Kotlin line 71
pub type Names = Elements<String>;

// Kotlin line 72
pub type Classes = Elements<Class<KotlinAny>>;

// Kotlin line 73
pub type Resolver = Box<dyn Fn(Names) -> Option<Classes>>;

// Kotlin line 75
#[derive(Debug, Clone, PartialEq)]
pub struct Packages {
    pub expected: String,
    pub actual: String,
}

impl Packages {
    pub fn new(expected: String, actual: String) -> Self {
        Self { expected, actual }
    }

    pub fn format(&self, simple_name: String, def: Option<TypeDef>) -> Names { Names::new(format!("{}.{}", self.expected, simple_name), format!("{}.{}", self.actual, simple_name), def) }
}

pub struct Packages_Companion {
    pub v0_9: Packages,
    pub v2_0: Packages,
}

impl Packages_Companion {
    pub fn new() -> Self {
        Self { v0_9: Packages::new("com.airbnb.viaduct.schema.generated".to_owned(), "actuals.airbnb.viaduct.schema.generated".to_owned()), v2_0: Packages::new("viaduct.api.grts".to_owned(), "actuals.api.generated".to_owned()) }
    }
}

// Kotlin line 93
pub struct ClassNames {
    pub no_scalars: Predicate<TypeDef>,
    pub is_eligible: Predicate<TypeDef>,
}

impl ClassNames {
    pub fn new() -> Self {
        Self { no_scalars: todo!("translate CallExpression at Kotlin line 94"), is_eligible: todo!("translate CallExpression at Kotlin line 95") }
    }

    pub fn is_eligible_with(&self, base_type_mapper: BaseTypeMapper) -> Predicate<TypeDef> { todo!("translate CallExpression at Kotlin line 97") }

    pub fn is_eligible_with(&self, base_type_mapper: BaseTypeMapper, schema: ViaductSchema) -> Predicate<TypeDef> { todo!("translate CallExpression at Kotlin line 102") }

    pub fn from_schema(&self, schema: ViaductSchema, packages: Packages, type_predicate: Predicate<TypeDef>) -> Vec<Names> { schema.types.as_sequence().todo!("translate CallExpression at Kotlin line 110").filter(todo!("translate CallableReferenceExpression at Kotlin line 111")).todo!("translate CallExpression at Kotlin line 112") }
}

// Kotlin line 128
pub struct Resolvers {
    class_not_found: bool,
}

impl Resolvers {
    pub fn new() -> Self {
        Self { class_not_found: todo!("derive property at Kotlin line 137") }
    }

    fn add_failure(&self, name: String) {
        diffs.add_failure(format!("{} was null", name), format!("Class {} not found", name), empty_array());
    }

    fn resolve(&self, class_diff: ClassDiff, ignorable: bool) -> Option<Classes> { todo!("translate CallExpression at Kotlin line 143").todo!("translate CallExpression at Kotlin line 145") }
}

pub struct Resolvers_v0_9 {
    pub class_diff: ClassDiff,
}

impl Resolvers_v0_9 {
    pub fn new(class_diff: ClassDiff) -> Self {
        Self { class_diff }
    }

    pub fn invoke(&self, names: Names) -> Option<Classes> {
        let def_name = todo!("translate SafeQualifiedExpression at Kotlin line 164");
        let ignorable = def_name == "Query".to_owned() || def_name == "Mutation".to_owned() || def_name == "Subscription".to_owned() || (todo!("translate IsExpression at Kotlin line 168") && names.def.supers.todo!("translate CallExpression at Kotlin line 168"));
        return names.resolve(self.class_diff, ignorable);
    }
}

pub struct Resolvers_v2_0 {
    pub class_diff: ClassDiff,
}

impl Resolvers_v2_0 {
    pub fn new(class_diff: ClassDiff) -> Self {
        Self { class_diff }
    }

    pub fn invoke(&self, names: Names) -> Option<Classes> { names.resolve(self.class_diff) }
}

// Kotlin line 179
#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    pub class_diff: ClassDiff,
    pub classes: Vec<Classes>,
}

impl Args {
    pub fn new(class_diff: ClassDiff, classes: Vec<Classes>) -> Self {
        Self { class_diff, classes }
    }
}

pub struct Args_Companion {

}

impl Args_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_env(&self, schema_resource_paths: Vec<String>) -> Args { todo!("translate WhenExpression at Kotlin line 186") }

    fn class_diff(&self, require_interface_defaults: bool) -> ClassDiff { ClassDiff::new(format!("{}.", expected), format!("{}.", actual), if require_interface_defaults {
        GRTInterfaceDefaultExpectations::new(format!("{}.", expected));
    } else {
        JavassistClassFinder::new();
    }) }

    pub fn v0_9(&self, packages: Packages, type_predicate: Predicate<TypeDef>, schema_resource_paths: Vec<String>) -> Args { packages.class_diff(true).todo!("translate CallExpression at Kotlin line 211") }

    pub fn v2_0(&self, packages: Packages, type_predicate: Predicate<TypeDef>, schema_resource_paths: Vec<String>) -> Args { packages.class_diff().todo!("translate CallExpression at Kotlin line 225") }
}

// Kotlin line 236
pub trait GRTInterfaceDefaultExpectations {
    fn expected_package(&self) -> String;
    fn delegate(&self) -> ClassFinder { JavassistClassFinder::new() }
    fn get_method_signatures(&self, cls: Class<KotlinAny>) -> Vec<MethodInfo> {
        let declared = self.delegate.get_method_signatures(cls);
        if !cls.name.starts_with(self.expected_package) { return declared };
        if cls.simple_name == "DefaultImpls".to_owned() {
            let iface = cls.enclosing_class.unwrap_or_else(|| return declared);
            let receiver = todo!("translate StringTemplateExpression at Kotlin line 251");
            let interface_methods = self.delegate.get_method_signatures(iface);
            return declared.todo!("translate CallExpression at Kotlin line 253");
        };
        if !cls.is_interface { return declared };
        let expected_methods = declared.todo!("translate CallExpression at Kotlin line 264");
        let default_impls = cls.declared_classes.todo!("translate CallExpression at Kotlin line 267").unwrap_or_else(|| return declared);
        let helpers = self.delegate.get_method_signatures(default_impls);
        let receiver = todo!("translate StringTemplateExpression at Kotlin line 269");
        let native_methods = expected_methods.todo!("translate CallExpression at Kotlin line 270");
        let dispatchers = helpers.todo!("translate CallExpression at Kotlin line 278");
        return native_methods + dispatchers;
    }
}

// Kotlin line 288
pub trait ClassfileDiffDefaults {
    fn greet(&self, name: String) -> String { format!("hello {}", name) }
    fn greet(&self, value: i32) -> String;
}

// Kotlin line 294
pub struct GRTInterfaceDefaultExpectationsTest {
    pub output: File,
    actual_name: String,
}

impl GRTInterfaceDefaultExpectationsTest {
    pub fn new() -> Self {
        Self { output: todo!("derive property at Kotlin line 295"), actual_name: "actuals.grtdiff.ClassfileDiffDefaults".to_owned() }
    }

    pub fn requires_and_executes_both_default_entry_points(&self) {
        compare().assert_empty_multiline("GRT compatibility API should agree".to_owned());
        URLClassLoader::new(vec![self.output.to_uri().to_url()], java_class.class_loader)::todo!("translate CallExpression at Kotlin line 301");
    }

    pub fn rejects_a_missing_native_default_body(&self) {
        let diffs = todo!("translate CallExpression at Kotlin line 320");
        assert_eq!(vec!["METHOD_MODIFIERS_AGREE".to_owned()], diffs.todo!("translate CallExpression at Kotlin line 326"));
    }

    pub fn rejects_a_missing_interface_default_argument_dispatcher(&self) {
        let diffs = todo!("translate CallExpression at Kotlin line 331");
        assert_eq!(vec!["CLASS_METHODS_AGREE".to_owned()], diffs.todo!("translate CallExpression at Kotlin line 332"));
        assert!(todo!("translate PostfixExpression at Kotlin line 333").contains(format!("greet\{}", default)));
    }

    pub fn rejects_a_missing_legacy_helper(&self) {
        let diffs = todo!("translate CallExpression at Kotlin line 338");
        assert_eq!(vec!["CLASS_METHODS_AGREE".to_owned()], diffs.todo!("translate CallExpression at Kotlin line 343"));
        assert!(diffs.single().context.ends_with("DefaultImpls".to_owned()));
    }

    pub fn abstract_overload_must_remain_abstract(&self) {
        let diffs = todo!("translate CallExpression at Kotlin line 349");
        assert_eq!(vec!["METHOD_MODIFIERS_AGREE".to_owned()], diffs.todo!("translate CallExpression at Kotlin line 352"));
    }

    fn compare(&self, mutate: Box<dyn Fn(CtClass) -> ()>) -> FailureCollector {
        let builders = KmClassFilesBuilder::new();
        builders.custom_class_builder(ClassKind::interface, KmName::new(self.actual_name.replace('.', '/'))).todo!("translate CallExpression at Kotlin line 359");
        builders.build_classfiles(self.output);
        let pool = ClassPool::new(true)::todo!("translate CallExpression at Kotlin line 385");
        let iface = pool.get(self.actual_name);
        mutate(iface);
        iface.write_file(self.output.path);
        return URLClassLoader::new(vec![self.output.to_uri().to_url()], java_class.class_loader)::todo!("translate CallExpression at Kotlin line 389");
    }
}

// Kotlin line 400
pub struct A {

}

impl A {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 402
pub struct B {

}

impl B {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 404
pub struct ClassfileDiffSanityTest {

}

impl ClassfileDiffSanityTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn compare_all_empty(&self) {
        let diffs = DiffTest::new(Args::new(ClassDiff::new("a".to_owned(), "b".to_owned()), empty_sequence()))::compare_all();
        assert!(diffs.is_empty);
    }

    pub fn compare_all_same(&self) {
        let diffs = DiffTest::new(Args::new(ClassDiff::new("actual".to_owned(), "actual".to_owned()), sequence_of(Classes::new(todo!("translate ClassLiteralExpression at Kotlin line 424").java, todo!("translate ClassLiteralExpression at Kotlin line 424").java, None), Classes::new(todo!("translate ClassLiteralExpression at Kotlin line 425").java, todo!("translate ClassLiteralExpression at Kotlin line 425").java, None))))::compare_all();
        assert!(diffs.is_empty);
    }

    pub fn compare_all_different(&self) {
        let diffs = DiffTest::new(Args::new(ClassDiff::new("actual".to_owned(), "actual".to_owned()), sequence_of(Classes::new(todo!("translate ClassLiteralExpression at Kotlin line 438").java, todo!("translate ClassLiteralExpression at Kotlin line 438").java, None))))::compare_all();
        assert!(diffs.len() > 0);
    }

    pub fn class_names_from_schema(&self) {
        let names = ClassNames::from_schema(create_schema(todo!("translate StringTemplateExpression at Kotlin line 449").trim_indent()), Packages::new("a".to_owned(), "b".to_owned()), todo!("translate LambdaExpression at Kotlin line 456"));
        assert!(names.todo!("translate CallExpression at Kotlin line 458"));
        assert_false(names.todo!("translate CallExpression at Kotlin line 459"));
        assert!(names.todo!("translate CallExpression at Kotlin line 460"));
    }

    pub fn class_names_no_scalars(&self) {
        let names = ClassNames::from_schema(create_schema(todo!("translate StringTemplateExpression at Kotlin line 467").trim_indent()), Packages::new("a".to_owned(), "b".to_owned()), ClassNames::no_scalars);
        assert!(names.todo!("translate CallExpression at Kotlin line 475"));
        assert_false(names.todo!("translate CallExpression at Kotlin line 476"));
    }

    pub fn class_names_is_eligible(&self) {
        let names = ClassNames::from_schema(create_schema(todo!("translate StringTemplateExpression at Kotlin line 483").trim_indent()), Packages::new("a".to_owned(), "b".to_owned()), ClassNames::is_eligible);
        assert!(names.todo!("translate CallExpression at Kotlin line 493"));
        assert_false(names.todo!("translate CallExpression at Kotlin line 494"));
        assert!(names.todo!("translate CallExpression at Kotlin line 495"));
    }

    pub fn packages_format(&self) {
        Packages::new("a".to_owned(), "b".to_owned())::format("Foo".to_owned(), None)::todo!("translate CallExpression at Kotlin line 501");
        todo!("translate PostfixExpression at Kotlin line 506").todo!("translate CallExpression at Kotlin line 506");
    }

    fn test_resolver(&self, mk_resolver: Box<dyn Fn(ClassDiff) -> Resolver>) {
        ClassDiff::new("a".to_owned(), "b".to_owned())::todo!("translate CallExpression at Kotlin line 515");
        ClassDiff::new("a".to_owned(), "b".to_owned())::todo!("translate CallExpression at Kotlin line 524");
        ClassDiff::new("a".to_owned(), "b".to_owned())::todo!("translate CallExpression at Kotlin line 533");
    }

    pub fn resolvers_v0_9(&self) {
        test_resolver(todo!("translate CallableReferenceExpression at Kotlin line 544"));
    }

    pub fn resolvers_v2_0(&self) {
        test_resolver(todo!("translate CallableReferenceExpression at Kotlin line 549"));
    }
}

pub struct ClassfileDiffSanityTest_DiffTest {
    pub args: Args,
}

impl ClassfileDiffSanityTest_DiffTest {
    pub fn new(args: Args) -> Self {
        Self { args }
    }
}
