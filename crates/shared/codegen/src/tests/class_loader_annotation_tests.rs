// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ClassLoaderAnnotationTests.kt
use std::collections::{HashMap, HashSet};
use crate::names::KmName;

// Kotlin line 14
pub struct Simple {

}

impl Simple {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 16
pub struct Single {
    pub i: i32,
}

impl Single {
    pub fn new(i: i32) -> Self {
        Self { i }
    }
}

// Kotlin line 20
pub struct ScalarParams {
    pub b: bool,
    pub byte: i8,
    pub c: char,
    pub d: f64,
    pub f: f32,
    pub i: i32,
    pub l: i64,
    pub s: i16,
}

impl ScalarParams {
    pub fn new(b: bool, byte: i8, c: char, d: f64, f: f32, i: i32, l: i64, s: i16) -> Self {
        Self { b, byte, c, d, f, i, l, s }
    }
}

// Kotlin line 31
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum E {
    A,
    B,
    C
}

// Kotlin line 39
pub struct OtherParams {
    pub a: Simple,
    pub e: E,
    pub k: KClass<KotlinAny>,
    pub s: String,
}

impl OtherParams {
    pub fn new(a: Simple, e: E, k: KClass<KotlinAny>, s: String) -> Self {
        Self { a, e, k, s }
    }
}

// Kotlin line 46
pub struct IntArrayParam {
    pub value: Vec<i32>,
}

impl IntArrayParam {
    pub fn new(value: Vec<i32>) -> Self {
        Self { value }
    }
}

// Kotlin line 50
pub struct StringArrayParam {
    pub params: String,
}

impl StringArrayParam {
    pub fn new(params: String) -> Self {
        Self { params }
    }
}

// Kotlin line 54
pub struct EmptyArrayParam {
    pub params: String,
}

impl EmptyArrayParam {
    pub fn new(params: String) -> Self {
        Self { params }
    }
}

// Kotlin line 60
pub trait HeavilyAnnotatedInterface {

}

// Kotlin line 80
pub struct ClassLoaderAnnotationTests {

}

impl ClassLoaderAnnotationTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn test_annotations(&self) {
        let km_ctx = KmClassFilesBuilder::new();
        let simple = KmAnnotation::new(todo!("translate ClassLiteralExpression at Kotlin line 86").km_name.to_string(), map_of());
        let annotations = set_of(todo!("translate BinaryExpression at Kotlin line 89"), todo!("translate BinaryExpression at Kotlin line 90"), todo!("translate BinaryExpression at Kotlin line 94"), todo!("translate BinaryExpression at Kotlin line 107"), todo!("translate BinaryExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 120"), todo!("translate BinaryExpression at Kotlin line 124"));
        km_ctx.custom_class_builder(ClassKind::interface, KmName::new(format!("{}/HeavilyAnnotatedInterface", actualspkg)), annotations);
        km_ctx.assert_no_diff(todo!("translate ClassLiteralExpression at Kotlin line 134"), format!("{}.HeavilyAnnotatedInterface", actualspkg));
    }
}

// Kotlin line 140
pub fn as_km_annotation() -> KmAnnotation { todo!("property initialization at Kotlin line 140") }

// Kotlin line 150
fn to_km_annotation_argument(value: Option<KotlinAny>) -> KmAnnotationArgument { todo!("translate WhenExpression at Kotlin line 151") }
