// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/ctdiff/JavaClassLoaderClassFinderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 16
pub struct JavaClassLoaderClassFinderTest {
    class_finder: Inferred,
}

impl JavaClassLoaderClassFinderTest {
    pub fn new() -> Self {
        Self { class_finder: JavaClassLoaderClassFinder::from_system_class_loader() }
    }
}

pub struct JavaClassLoaderClassFinderTest_FindTests {

}

impl JavaClassLoaderClassFinderTest_FindTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn find_loads_class_by_fully_qualified_name(&self) {
        let cls = class_finder.find("java.lang.String".to_owned());
        todo!("translate BinaryExpression at Kotlin line 24");
    }

    pub fn find_loads_nested_class(&self) {
        let cls = class_finder.find(format!("actualspkg.AgreementTests\{}", empty_class));
        todo!("translate BinaryExpression at Kotlin line 30");
    }

    pub fn find_throws_class_not_found_exception_for_non_existent_class(&self) {
        todo!("translate CallExpression at Kotlin line 35");
    }

    pub fn find_loads_interface(&self) {
        let cls = class_finder.find("java.lang.Runnable".to_owned());
        todo!("translate BinaryExpression at Kotlin line 43");
    }

    pub fn find_loads_enum(&self) {
        let cls = class_finder.find(format!("java.lang.Thread\{}", state));
        todo!("translate BinaryExpression at Kotlin line 49");
    }

    pub fn find_loads_annotation_class(&self) {
        let cls = class_finder.find("actualspkg.Testing".to_owned());
        todo!("translate BinaryExpression at Kotlin line 55");
    }
}

pub struct JavaClassLoaderClassFinderTest_GetClassAnnotationsTests {

}

impl JavaClassLoaderClassFinderTest_GetClassAnnotationsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_class_annotations_returns_empty_list_for_unannotated_class(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 63").java;
        let annotations = class_finder.get_class_annotations(cls);
        annotations.should_be_empty();
    }

    pub fn get_class_annotations_returns_annotations_for_annotated_class(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 70").java;
        let annotations = class_finder.get_class_annotations(cls);
        todo!("translate BinaryExpression at Kotlin line 72");
        todo!("translate BinaryExpression at Kotlin line 73");
        todo!("translate BinaryExpression at Kotlin line 74");
    }

    pub fn get_class_annotations_excludes_kotlin_metadata_annotation(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 80").java;
        let annotations = class_finder.get_class_annotations(cls);
        todo!("translate BinaryExpression at Kotlin line 82");
    }

    pub fn get_class_annotations_returns_multiple_annotations(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 88").java;
        let annotations = class_finder.get_class_annotations(cls);
        todo!("translate BinaryExpression at Kotlin line 91");
        todo!("translate BinaryExpression at Kotlin line 92");
    }
}

pub struct JavaClassLoaderClassFinderTest_GetFieldAnnotationsTests {

}

impl JavaClassLoaderClassFinderTest_GetFieldAnnotationsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_field_annotations_returns_empty_list_for_unannotated_field(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 100").java;
        let annotations = class_finder.get_field_annotations(cls, "f1".to_owned());
        annotations.should_be_empty();
    }

    pub fn get_field_annotations_returns_annotations_for_annotated_field(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 107").java;
        let annotations = class_finder.get_field_annotations(cls, "f2".to_owned());
        todo!("translate BinaryExpression at Kotlin line 109");
        todo!("translate BinaryExpression at Kotlin line 110");
        todo!("translate BinaryExpression at Kotlin line 111");
    }

    pub fn get_field_annotations_throws_for_non_existent_field(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 116").java;
        todo!("translate CallExpression at Kotlin line 117");
    }

    pub fn get_field_annotations_works_for_private_field(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 124").java;
        let annotations = class_finder.get_field_annotations(cls, "f5".to_owned());
        annotations.should_be_empty();
    }
}

pub struct JavaClassLoaderClassFinderTest_GetMethodSignaturesTests {

}

impl JavaClassLoaderClassFinderTest_GetMethodSignaturesTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_method_signatures_returns_method_info_for_all_declared_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 134").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 138");
        let signatures = methods.todo!("translate CallExpression at Kotlin line 140");
        todo!("translate BinaryExpression at Kotlin line 141");
        todo!("translate BinaryExpression at Kotlin line 142");
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
    }

    pub fn get_method_signatures_excludes_jacoco_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 149").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 151");
    }

    pub fn get_method_signatures_returns_correct_modifiers(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 156").java;
        let methods = class_finder.get_method_signatures(cls);
        let public_method = todo!("translate PostfixExpression at Kotlin line 158");
        todo!("translate BinaryExpression at Kotlin line 159");
    }

    pub fn get_method_signatures_returns_annotations_for_annotated_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 164").java;
        let methods = class_finder.get_method_signatures(cls);
        let annotated_method = todo!("translate PostfixExpression at Kotlin line 166");
        todo!("translate BinaryExpression at Kotlin line 167");
        todo!("translate BinaryExpression at Kotlin line 168");
    }

    pub fn get_method_signatures_handles_arrays_correctly(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 173").java;
        let methods = class_finder.get_method_signatures(cls);
        let array_method = todo!("translate PostfixExpression at Kotlin line 175");
        todo!("translate BinaryExpression at Kotlin line 176");
    }

    pub fn get_method_signatures_handles_primitive_arrays(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 181").java;
        let methods = class_finder.get_method_signatures(cls);
        let primitive_array_method = todo!("translate PostfixExpression at Kotlin line 183");
        todo!("translate BinaryExpression at Kotlin line 184");
    }

    pub fn get_method_signatures_handles_2_d_arrays(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 189").java;
        let methods = class_finder.get_method_signatures(cls);
        let two_d_array_method = todo!("translate PostfixExpression at Kotlin line 191");
        todo!("translate BinaryExpression at Kotlin line 192");
    }
}

pub struct JavaClassLoaderClassFinderTest_GetConstructorSignaturesTests {

}

impl JavaClassLoaderClassFinderTest_GetConstructorSignaturesTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_constructor_signatures_returns_constructor_info(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 200").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 204");
        let signatures = ctors.todo!("translate CallExpression at Kotlin line 206");
        todo!("translate BinaryExpression at Kotlin line 208");
        todo!("translate BinaryExpression at Kotlin line 209");
    }

    pub fn get_constructor_signatures_returns_correct_modifiers(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 214").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        let public_ctor = todo!("translate PostfixExpression at Kotlin line 217");
        todo!("translate BinaryExpression at Kotlin line 218");
    }

    pub fn get_constructor_signatures_returns_annotations_for_annotated_constructors(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 223").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        let annotated_ctor = ctors.todo!("translate CallExpression at Kotlin line 225");
        todo!("translate BinaryExpression at Kotlin line 226");
    }

    pub fn get_constructor_signatures_handles_default_constructor(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 231").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 233");
        todo!("translate BinaryExpression at Kotlin line 235");
    }
}

pub struct JavaClassLoaderClassFinderTest_TypeDescriptorTests {

}

impl JavaClassLoaderClassFinderTest_TypeDescriptorTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn type_descriptors_for_all_primitive_types(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 243").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 247");
        todo!("translate BinaryExpression at Kotlin line 250");
        todo!("translate BinaryExpression at Kotlin line 253");
        todo!("translate BinaryExpression at Kotlin line 256");
        todo!("translate BinaryExpression at Kotlin line 259");
        todo!("translate BinaryExpression at Kotlin line 262");
        todo!("translate BinaryExpression at Kotlin line 265");
        todo!("translate BinaryExpression at Kotlin line 268");
        todo!("translate BinaryExpression at Kotlin line 271");
    }

    pub fn type_descriptor_for_primitive_return_types(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 276").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 279");
        todo!("translate BinaryExpression at Kotlin line 280");
        todo!("translate BinaryExpression at Kotlin line 281");
        todo!("translate BinaryExpression at Kotlin line 282");
        todo!("translate BinaryExpression at Kotlin line 283");
        todo!("translate BinaryExpression at Kotlin line 284");
        todo!("translate BinaryExpression at Kotlin line 285");
        todo!("translate BinaryExpression at Kotlin line 286");
    }
}

pub struct JavaClassLoaderClassFinderTest_FactoryMethodTests {

}

impl JavaClassLoaderClassFinderTest_FactoryMethodTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_system_class_loader_creates_working_finder(&self) {
        let finder = JavaClassLoaderClassFinder::from_system_class_loader();
        let cls = finder.find("java.lang.String".to_owned());
        todo!("translate BinaryExpression at Kotlin line 296");
    }

    pub fn custom_class_loader_is_used_for_class_loading(&self) {
        let custom_loader = todo!("translate ObjectLiteralExpression at Kotlin line 301");
        let finder = JavaClassLoaderClassFinder::new(custom_loader);
        todo!("translate BinaryExpression at Kotlin line 310");
    }
}

pub struct JavaClassLoaderClassFinderTest_EnumTests {

}

impl JavaClassLoaderClassFinderTest_EnumTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_method_signatures_handles_enum_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 320").java;
        let methods = class_finder.get_method_signatures(cls);
        let signatures = methods.todo!("translate CallExpression at Kotlin line 324");
        todo!("translate BinaryExpression at Kotlin line 325");
        todo!("translate BinaryExpression at Kotlin line 326");
    }

    pub fn get_constructor_signatures_handles_enum_constructors(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 331").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 334");
        todo!("translate BinaryExpression at Kotlin line 335");
    }
}

pub struct JavaClassLoaderClassFinderTest_InterfaceTests {

}

impl JavaClassLoaderClassFinderTest_InterfaceTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_method_signatures_returns_interface_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 343").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 346");
        todo!("translate BinaryExpression at Kotlin line 347");
    }

    pub fn get_constructor_signatures_returns_empty_for_interface(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 352").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        ctors.should_be_empty();
    }
}

pub struct JavaClassLoaderClassFinderTest_EdgeCaseTests {

}

impl JavaClassLoaderClassFinderTest_EdgeCaseTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn handles_class_with_no_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 362").java;
        let methods = class_finder.get_method_signatures(cls);
        methods.should_be_empty();
    }

    pub fn handles_class_with_only_static_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 369").java;
        let methods = class_finder.get_method_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 371");
        todo!("translate BinaryExpression at Kotlin line 372");
    }

    pub fn handles_generic_method_parameters(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 377").java;
        let methods = class_finder.get_method_signatures(cls);
        let generic_method = todo!("translate PostfixExpression at Kotlin line 379");
        todo!("translate BinaryExpression at Kotlin line 380");
    }

    pub fn handles_abstract_class(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 385").java;
        let methods = class_finder.get_method_signatures(cls);
        let abstract_method = todo!("translate PostfixExpression at Kotlin line 387");
        todo!("translate BinaryExpression at Kotlin line 388");
    }

    pub fn handles_protected_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 393").java;
        let methods = class_finder.get_method_signatures(cls);
        let protected_method = todo!("translate PostfixExpression at Kotlin line 395");
        todo!("translate BinaryExpression at Kotlin line 396");
    }

    pub fn handles_private_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 401").java;
        let methods = class_finder.get_method_signatures(cls);
        let private_method = todo!("translate PostfixExpression at Kotlin line 403");
        todo!("translate BinaryExpression at Kotlin line 404");
    }

    pub fn handles_final_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 409").java;
        let methods = class_finder.get_method_signatures(cls);
        let final_method = todo!("translate PostfixExpression at Kotlin line 411");
        todo!("translate BinaryExpression at Kotlin line 412");
    }

    pub fn handles_object_array_return_type(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 417").java;
        let methods = class_finder.get_method_signatures(cls);
        let array_return_method = todo!("translate PostfixExpression at Kotlin line 419");
        todo!("translate BinaryExpression at Kotlin line 420");
    }

    pub fn handles_3_d_array_parameter(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 425").java;
        let methods = class_finder.get_method_signatures(cls);
        let three_d_array_method = todo!("translate PostfixExpression at Kotlin line 427");
        todo!("translate BinaryExpression at Kotlin line 428");
    }

    pub fn handles_static_fields(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 433").java;
        let annotations = class_finder.get_field_annotations(cls, "staticField".to_owned());
        annotations.should_be_empty();
    }

    pub fn handles_synchronized_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 440").java;
        let methods = class_finder.get_method_signatures(cls);
        let sync_method = todo!("translate PostfixExpression at Kotlin line 442");
        todo!("translate BinaryExpression at Kotlin line 443");
    }

    pub fn handles_native_methods(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 449").java;
        let methods = class_finder.get_method_signatures(cls);
        let native_methods = methods.todo!("translate CallExpression at Kotlin line 451");
        todo!("translate BinaryExpression at Kotlin line 452");
    }

    pub fn handles_varargs_method(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 457").java;
        let methods = class_finder.get_method_signatures(cls);
        let varargs_method = todo!("translate PostfixExpression at Kotlin line 459");
        todo!("translate BinaryExpression at Kotlin line 461");
    }
}

pub struct JavaClassLoaderClassFinderTest_MultipleConstructorsTests {

}

impl JavaClassLoaderClassFinderTest_MultipleConstructorsTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn handles_multiple_constructors_with_different_visibility(&self) {
        let cls = todo!("translate ClassLiteralExpression at Kotlin line 469").java;
        let ctors = class_finder.get_constructor_signatures(cls);
        todo!("translate BinaryExpression at Kotlin line 472");
        let public_ctor = todo!("translate PostfixExpression at Kotlin line 474");
        todo!("translate BinaryExpression at Kotlin line 475");
        let private_ctor = todo!("translate PostfixExpression at Kotlin line 477");
        todo!("translate BinaryExpression at Kotlin line 478");
        let protected_ctor = todo!("translate PostfixExpression at Kotlin line 480");
        todo!("translate BinaryExpression at Kotlin line 481");
    }
}

pub struct JavaClassLoaderClassFinderTest_MultiAnnotatedClass {

}

impl JavaClassLoaderClassFinderTest_MultiAnnotatedClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct JavaClassLoaderClassFinderTest_MethodTestClass {

}

impl JavaClassLoaderClassFinderTest_MethodTestClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn no_args(&self) -> Inferred { Unit }

    pub fn with_primitive_args(&self, i: i32, l: i64, b: bool) -> Inferred { Unit }

    pub fn with_object_args(&self, s: String, list: Vec<String>) -> Inferred { Unit }

    pub fn returns_object(&self) -> String { "".to_owned() }
}

pub struct JavaClassLoaderClassFinderTest_ArrayMethodClass {

}

impl JavaClassLoaderClassFinderTest_ArrayMethodClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn array_method(&self, arr: Vec<String>) -> Inferred { Unit }

    pub fn primitive_array_method(&self, arr: Vec<i32>) -> Inferred { Unit }

    pub fn two_d_array_method(&self, arr: Vec<Vec<i32>>) -> Inferred { Unit }

    pub fn return_object_array(&self) -> Vec<KotlinAny> { empty_array() }

    pub fn three_d_array_method(&self, arr: Vec<Vec<DoubleArray>>) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_ConstructorTestClass {

}

impl JavaClassLoaderClassFinderTest_ConstructorTestClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct JavaClassLoaderClassFinderTest_PrimitiveTypesClass {

}

impl JavaClassLoaderClassFinderTest_PrimitiveTypesClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn void_method(&self) -> Inferred { Unit }

    pub fn boolean_method(&self, b: bool) -> Inferred { Unit }

    pub fn byte_method(&self, b: i8) -> Inferred { Unit }

    pub fn char_method(&self, c: char) -> Inferred { Unit }

    pub fn short_method(&self, s: i16) -> Inferred { Unit }

    pub fn int_method(&self, i: i32) -> Inferred { Unit }

    pub fn long_method(&self, l: i64) -> Inferred { Unit }

    pub fn float_method(&self, f: f32) -> Inferred { Unit }

    pub fn double_method(&self, d: f64) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_PrimitiveReturnClass {

}

impl JavaClassLoaderClassFinderTest_PrimitiveReturnClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn return_boolean(&self) -> bool { false }

    pub fn return_byte(&self) -> i8 { 0 }

    pub fn return_char(&self) -> char { 'a' }

    pub fn return_short(&self) -> i16 { 0 }

    pub fn return_int(&self) -> i32 { 0 }

    pub fn return_long(&self) -> i64 { 0i64 }

    pub fn return_float(&self) -> f32 { 0f }

    pub fn return_double(&self) -> f64 { 0.0 }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JavaClassLoaderClassFinderTest_TestEnum {
    VALUE_A,
    VALUE_B
}

pub trait JavaClassLoaderClassFinderTest_TestInterface {
    fn interface_method(&self, s: String) -> String;
}

pub struct JavaClassLoaderClassFinderTest_EmptyTestClass {

}

impl JavaClassLoaderClassFinderTest_EmptyTestClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct JavaClassLoaderClassFinderTest_StaticMethodsClass {

}

impl JavaClassLoaderClassFinderTest_StaticMethodsClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn static_method(&self) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_GenericMethodClass {

}

impl JavaClassLoaderClassFinderTest_GenericMethodClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generic_method(&self, list: Vec<String>) -> Vec<i32> { vec![] }
}

pub struct JavaClassLoaderClassFinderTest_AbstractTestClass {

}

impl JavaClassLoaderClassFinderTest_AbstractTestClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn abstract_method(&self) -> String { todo!("missing body at Kotlin line 589") }

    pub fn concrete_method(&self) -> i32 { 42 }
}

pub struct JavaClassLoaderClassFinderTest_VisibilityTestClass {

}

impl JavaClassLoaderClassFinderTest_VisibilityTestClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn protected_method(&self) -> Inferred { Unit }

    fn private_method(&self) -> Inferred { Unit }

    pub fn internal_method(&self) -> Inferred { Unit }

    pub fn final_method(&self) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_FieldTestClass {

}

impl JavaClassLoaderClassFinderTest_FieldTestClass {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct JavaClassLoaderClassFinderTest_FieldTestClass_Companion {
    pub static_field: i32,
}

impl JavaClassLoaderClassFinderTest_FieldTestClass_Companion {
    pub fn new() -> Self {
        Self { static_field: 0 }
    }
}

pub struct JavaClassLoaderClassFinderTest_SynchronizedTestClass {

}

impl JavaClassLoaderClassFinderTest_SynchronizedTestClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn synchronized_method(&self) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_VarargsTestClass {

}

impl JavaClassLoaderClassFinderTest_VarargsTestClass {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn varargs_method(&self, args: String) -> Inferred { Unit }
}

pub struct JavaClassLoaderClassFinderTest_MultiConstructorClass {

}

impl JavaClassLoaderClassFinderTest_MultiConstructorClass {
    pub fn new() -> Self {
        Self {  }
    }
}
