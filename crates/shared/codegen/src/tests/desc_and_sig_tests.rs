// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/DescAndSigTests.kt
use std::collections::{HashMap, HashSet};
use crate::shared_utils::KM_UNIT_TYPE;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;

// Kotlin line 24
pub const ACTUALSPKG: &'static str = "actualspkg";

// Kotlin line 26
pub fn add_fun(receiver: CustomClassBuilder, name: String, ret_type: KmType, params: Vec<KmValueParameter>, body: Option<String>, is_suspend: bool) -> KmFunction {
    let result = KmFunction::new(name)::todo!("translate CallExpression at Kotlin line 34");
    if is_suspend {
        self.add_suspend_function(result, ret_type, body);
    } else {
        self.add_function(result, body);
    };
    return result;
}

// Kotlin line 48
pub fn add_ctor(receiver: CustomClassBuilder, params: Vec<KmValueParameter>, body: String) {
    self.add_constructor(KmConstructor::new()::todo!("translate CallExpression at Kotlin line 53"), body);
}

// Kotlin line 61
pub struct EmptyClass {

}

impl EmptyClass {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 63
pub struct EmptyClassTest {

}

impl EmptyClassTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new(format!("{}/EmptyClass", actualspkg))).add_empty_ctor();
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 70"), format!("{}.EmptyClass", actualspkg));
    }
}

// Kotlin line 74
#[derive(Debug, Clone, PartialEq)]
pub struct DataClassWithDefaultValue {
    pub s: String,
}

impl DataClassWithDefaultValue {
    pub fn new(s: String) -> Self {
        Self { s }
    }
}

// Kotlin line 78
pub struct DataClassWithDefaultValueTest {

}

impl DataClassWithDefaultValueTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.data_class_builder(KmName::new(format!("{}/DataClassWithDefaultValue", actualspkg))).todo!("translate CallExpression at Kotlin line 82");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 88"), format!("{}.DataClassWithDefaultValue", actualspkg));
    }
}

// Kotlin line 92
pub struct NotNullTypes {
    pub p1: String,
    pub p2: bool,
    pub p3: Vec<char>,
}

impl NotNullTypes {
    pub fn new() -> Self {
        Self { p1: "".to_owned(), p2: false, p3: vec![] }
    }

    pub fn f1(&self, a1: KotlinAny, a2: bool, a3: i8, a4: char) -> f64 { 1.0 }

    pub fn f2(&self, a1: Vec<f32>, a2: Vec<i32>, a3: Vec<i16>) -> Vec<String> { vec![] }
}

// Kotlin line 112
pub struct NotNullTypesTest {

}

impl NotNullTypesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new(format!("{}/NotNullTypes", actualspkg))).todo!("translate CallExpression at Kotlin line 116");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 155"), format!("{}.NotNullTypes", actualspkg));
    }
}

// Kotlin line 159
pub struct NullTypes {
    pub p1: Option<String>,
    pub p2: Option<bool>,
    pub p3: Option<Vec<Option<i8>>>,
}

impl NullTypes {
    pub fn new() -> Self {
        Self { p1: None, p2: None, p3: None }
    }

    pub fn f1(&self, a1: Option<KotlinAny>, a2: Option<f32>, a3: Option<i32>, a4: Option<i64>) -> Option<i16> { None }

    pub fn f2(&self, a1: Option<Vec<Option<String>>>, a2: Option<Vec<Option<bool>>>, a3: Option<Vec<Option<i8>>>) -> Option<Vec<Option<i16>>> { None }
}

// Kotlin line 179
pub struct NullTypesTest {

}

impl NullTypesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new(format!("{}/NullTypes", actualspkg))).todo!("translate CallExpression at Kotlin line 183");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 227"), format!("{}.NullTypes", actualspkg));
    }
}

// Kotlin line 231
pub struct UnitTypes {
    pub p: i32,
}

impl UnitTypes {
    pub fn new(p: i32) -> Self {
        Self { p }
    }

    pub fn f1(&self, a1: Option<String>) -> Inferred { Unit }

    pub fn f2(&self, a1: ()) -> Inferred { Unit }
}

// Kotlin line 240
pub struct UnitTypesTest {

}

impl UnitTypesTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn unit_type_tests(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::class, KmName::new(format!("{}/UnitTypes", actualspkg))).todo!("translate CallExpression at Kotlin line 244");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 265"), format!("{}.UnitTypes", actualspkg));
    }
}

// Kotlin line 269
pub trait BasicInterface {
    fn fn_(&self, a: i32) -> String;
}

// Kotlin line 273
pub struct BasicInterfaceTest {

}

impl BasicInterfaceTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::interface, KmName::new(format!("{}/BasicInterface", actualspkg))).todo!("translate CallExpression at Kotlin line 277");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 285"), format!("{}.BasicInterface", actualspkg));
    }
}

// Kotlin line 289
#[derive(Debug, Clone, PartialEq)]
pub struct DataClass {
    pub a: String,
    pub b: Option<i32>,
}

impl DataClass {
    pub fn new(a: String, b: Option<i32>) -> Self {
        Self { a, b }
    }
}

// Kotlin line 294
pub struct DataClassTest {

}

impl DataClassTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.data_class_builder(KmName::new(format!("{}/DataClass", actualspkg))).todo!("translate CallExpression at Kotlin line 298");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 306"), format!("{}.DataClass", actualspkg));
    }
}

// Kotlin line 310
pub trait SuspendFun {
    async fn foo(&self, p: Vec<i32>) -> i32;
    async fn bar(&self) -> KotlinAny;
}

// Kotlin line 316
pub struct SuspendFunTest {

}

impl SuspendFunTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn should_match(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        km_ctx.custom_class_builder(ClassKind::interface, KmName::new(format!("{}/SuspendFun", actualspkg))).todo!("translate CallExpression at Kotlin line 320");
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 336"), format!("{}.SuspendFun", actualspkg));
    }
}
