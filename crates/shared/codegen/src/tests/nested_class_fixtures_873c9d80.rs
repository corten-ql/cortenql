// Draft only. Source core/shared/codegen/src/test/kotlin/expectedspkg/NestedClassFixtures.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait Outer {

}

pub trait Outer_Inner {

}

pub trait Outer_Inner_Center {

}

// Kotlin line 11
pub trait InterfaceWithNestedClass {

}

pub struct InterfaceWithNestedClass_NestedClass {

}

impl InterfaceWithNestedClass_NestedClass {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 15
pub struct DeeplyNestedClasses {

}

impl DeeplyNestedClasses {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DeeplyNestedClasses_N1 {

}

impl DeeplyNestedClasses_N1 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DeeplyNestedClasses_N1_N2 {

}

impl DeeplyNestedClasses_N1_N2 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DeeplyNestedClasses_N1_N2_N3 {

}

impl DeeplyNestedClasses_N1_N2_N3 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DeeplyNestedClasses_N1_N2_M3 {

}

impl DeeplyNestedClasses_N1_N2_M3 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DeeplyNestedClasses_N1_M2 {

}

impl DeeplyNestedClasses_N1_M2 {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 27
pub trait IA_1 {

}

pub trait IA_1_IA_2 {

}

// Kotlin line 31
pub trait IB_1 {

}

pub trait IB_1_IB_2 {

}

// Kotlin line 35
pub struct MultipleNestedInheritance {

}

impl MultipleNestedInheritance {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MultipleNestedInheritance_N1 {

}

impl MultipleNestedInheritance_N1 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct MultipleNestedInheritance_N1_N2 {

}

impl MultipleNestedInheritance_N1_N2 {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 45
pub struct ClassWithNestAndReference {

}

impl ClassWithNestAndReference {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn n(&self) -> N { TODO::new() }
}

pub struct ClassWithNestAndReference_N {

}

impl ClassWithNestAndReference_N {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 51
pub struct ClassWithNestAndReference2 {

}

impl ClassWithNestAndReference2 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ClassWithNestAndReference2_A {

}

impl ClassWithNestAndReference2_A {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ClassWithNestAndReference2_A_B {

}

impl ClassWithNestAndReference2_A_B {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn a(&self) -> A { A::new() }
}

// Kotlin line 59
pub trait IC_1 {

}

pub trait IC_1_IC_2 {

}

// Kotlin line 63
pub trait ID_1 {

}

pub trait ID_1_ID_2 {

}

// Kotlin line 67
pub struct TransitiveNestedInheritance {

}

impl TransitiveNestedInheritance {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct TransitiveNestedInheritance_N1 {

}

impl TransitiveNestedInheritance_N1 {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct TransitiveNestedInheritance_N1_N2 {

}

impl TransitiveNestedInheritance_N1_N2 {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 73
pub struct HasNestedProp {
    pub x: Inner,
}

impl HasNestedProp {
    pub fn new() -> Self {
        Self { x: TODO::new() }
    }
}

// Kotlin line 77
pub struct HasNestedTypeParam<T> {

}

impl<T> HasNestedTypeParam<T> {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 79
pub struct HasNestedCtorParam {
    pub x: Inner,
}

impl HasNestedCtorParam {
    pub fn new(x: Inner) -> Self {
        Self { x }
    }
}

// Kotlin line 83
pub struct HasNestedMethodParam {

}

impl HasNestedMethodParam {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn f(&self, x: Inner) -> Inferred { Unit }
}

// Kotlin line 87
pub struct HasNestedMethodReturn {

}

impl HasNestedMethodReturn {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn f(&self) -> Inner { TODO::new() }
}

// Kotlin line 91
pub struct HasMethodNestedRef {

}

impl HasMethodNestedRef {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn f(&self) {
        let x: Inner;
    }
}

// Kotlin line 97
pub struct HasPropertyNestedRef {
    pub prop: KotlinAny,
}

impl HasPropertyNestedRef {
    pub fn new() -> Self {
        Self { prop: todo!("derive property at Kotlin line 98") }
    }
}

// Kotlin line 101
pub struct HasCtorNestedRef {

}

impl HasCtorNestedRef {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 107
pub trait InterfaceWithDefaults1 {
    fn f(&self) -> i32 { 1 }
}

// Kotlin line 111
pub trait InterfaceWithDefaults2 {
    fn g(&self) -> i32 { 2 }
}

// Kotlin line 115
pub struct ClassExtendsInterfaceWithDefaults {

}

impl ClassExtendsInterfaceWithDefaults {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 117
pub struct ClassExtendsInterfaceWithDefaults2 {

}

impl ClassExtendsInterfaceWithDefaults2 {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 121
pub trait InterfaceExtendsInterfaceWithDefaults {

}

// Kotlin line 123
pub trait InterfaceExtendsInterfaceWithDefaults2 {
    fn f(&self) -> i32 { 2 }
}

// Kotlin line 127
pub trait InterfaceExtendsInterfaceWithDefaults3 {
    fn f(&self) -> i32 { todo!("translate SuperExpression at Kotlin line 128").f() }
}

// Kotlin line 131
pub struct AOuter {
    pub inner: AInner,
}

impl AOuter {
    pub fn new(inner: AInner) -> Self {
        Self { inner }
    }
}

pub struct AOuter_AInner {

}

impl AOuter_AInner {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 153
pub struct HasNestedClassAnnotation {

}

impl HasNestedClassAnnotation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 156
pub struct HasNestedCtorAnnotation {

}

impl HasNestedCtorAnnotation {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 161
pub struct HasNestedCtorParamAnnotation {
    pub x: i32,
}

impl HasNestedCtorParamAnnotation {
    pub fn new(x: i32) -> Self {
        Self { x }
    }
}

// Kotlin line 165
pub struct HasNestedTypeParamAnnotation<T> {

}

impl<T> HasNestedTypeParamAnnotation<T> {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 171
pub struct HasNestedMethodAnnotation {

}

impl HasNestedMethodAnnotation {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn x(&self) -> Inferred { Unit }
}

// Kotlin line 176
pub struct HasNestedFieldAnnotation {
    pub x: i32,
}

impl HasNestedFieldAnnotation {
    pub fn new() -> Self {
        Self { x: 0 }
    }
}

// Kotlin line 181
pub struct HasNestedPropertyGetterAnnotation {
    pub x: i32,
}

impl HasNestedPropertyGetterAnnotation {
    pub fn new() -> Self {
        Self { x: todo!("derive property at Kotlin line 182") }
    }
}

// Kotlin line 186
pub struct HasNestedPropertySetterAnnotation {
    pub x: i32,
}

impl HasNestedPropertySetterAnnotation {
    pub fn new() -> Self {
        Self { x: todo!("derive property at Kotlin line 187") }
    }
}

// Kotlin line 193
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnumHasNestedClass {
    Value
}

pub struct EnumHasNestedClass_Nested {

}

impl EnumHasNestedClass_Nested {
    pub fn new() -> Self {
        Self {  }
    }
}
