// Draft only. Source core/shared/codegen/src/test/kotlin/viaduct/codegen/km/NestedClassTest.kt
use std::collections::{HashMap, HashSet};
use crate::ct_utils::as_ct_name;
use crate::km_metadata_diff::KmMetadataDiff;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;

// Kotlin line 60
pub struct InterfaceDefaultCaller {

}

impl InterfaceDefaultCaller {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 62
pub struct NestedClassTest {
    nested_annotation: Inferred,
    nested_annotations: Inferred,
}

impl NestedClassTest {
    pub fn new() -> Self {
        Self { nested_annotation: KmAnnotation::new(todo!("translate ClassLiteralExpression at Kotlin line 64").km_name.to_string(), map_of(todo!("translate BinaryExpression at Kotlin line 66"))), nested_annotations: set_of(todo!("translate BinaryExpression at Kotlin line 71")) }
    }

    fn assert_equals(&self, expected: KClass<KotlinAny>, build_actual: Inferred) {
        let ctx = KmClassFilesBuilder::new();
        let actual_name = KmName::new(todo!("translate StringTemplateExpression at Kotlin line 78"));
        ctx.todo!("translate CallExpression at Kotlin line 79");
        ctx.assert_no_diff(expected, actual_name.as_java_binary_name.to_string());
    }

    fn build_with_default_metadata(&self, expected: KClass<KotlinAny>, build_actual: Inferred) -> KotlinAny {
        let ctx = KmClassFilesBuilder::new();
        let actual_name = KmName::new(todo!("translate StringTemplateExpression at Kotlin line 90"));
        ctx.build_actual(actual_name);
        let implementation_name = if expected.java.is_interface {
            KmName::new(todo!("translate StringTemplateExpression at Kotlin line 93"))::todo!("translate CallExpression at Kotlin line 93");
        } else {
            actual_name;
        };
        let loader = ctx.build_class_loader();
        KmMetadataDiff::new(expected.java.package_name, actualspkg)::todo!("translate CallExpression at Kotlin line 103");
        return loader.load_class(implementation_name.as_java_binary_name.to_string()).get_declared_constructor().new_instance();
    }

    fn nest(&self, name: String, kind: ClassKind, add_empty_ctor: bool, block: Inferred) -> Inferred { nested_class_builder(JavaIdName::new(name), kind).todo!("translate CallExpression at Kotlin line 115") }

    pub fn class_nested_in_interface(&self) {
        todo!("translate CallExpression at Kotlin line 124");
    }

    pub fn deeply_nested_classes(&self) {
        todo!("translate CallExpression at Kotlin line 133");
    }

    pub fn class_with_multiply_nested_supers(&self) {
        todo!("translate CallExpression at Kotlin line 149");
    }

    pub fn class_with_nest_and_reference(&self) {
        todo!("translate CallExpression at Kotlin line 166");
    }

    pub fn class_with_nest_and_reference_2(&self) {
        todo!("translate CallExpression at Kotlin line 184");
    }

    pub fn class_with_transitively_nested_supers(&self) {
        todo!("translate CallExpression at Kotlin line 205");
    }

    pub fn class_with_nested_prop(&self) {
        todo!("translate CallExpression at Kotlin line 220");
    }

    pub fn class_with_nested_type_param(&self) {
        todo!("translate CallExpression at Kotlin line 237");
    }

    pub fn class_with_nested_method_param(&self) {
        todo!("translate CallExpression at Kotlin line 250");
    }

    pub fn class_with_nested_method_return(&self) {
        todo!("translate CallExpression at Kotlin line 269");
    }

    pub fn class_with_nested_ctor_param(&self) {
        todo!("translate CallExpression at Kotlin line 285");
    }

    pub fn property_nested_ref(&self) {
        todo!("translate CallExpression at Kotlin line 302");
    }

    pub fn method_nested_ref(&self) {
        todo!("translate CallExpression at Kotlin line 322");
    }

    pub fn ctor_nested_ref(&self) {
        todo!("translate CallExpression at Kotlin line 338");
    }

    pub fn class_extends_interface_with_defaults(&self) {
        let instance = todo!("translate CallExpression at Kotlin line 351");
        todo!("translate BinaryExpression at Kotlin line 358");
    }

    pub fn class_extends_interface_with_defaults_2(&self) {
        let instance = todo!("translate CallExpression at Kotlin line 363");
        todo!("translate BinaryExpression at Kotlin line 371");
        todo!("translate BinaryExpression at Kotlin line 372");
    }

    pub fn interface_extends_interface_with_defaults(&self) {
        let instance = todo!("translate CallExpression at Kotlin line 377");
        todo!("translate BinaryExpression at Kotlin line 383");
    }

    pub fn interface_extends_interface_with_defaults_2(&self) {
        let instance = todo!("translate CallExpression at Kotlin line 388");
        todo!("translate BinaryExpression at Kotlin line 402");
    }

    pub fn interface_extends_interface_with_defaults_3(&self) {
        let instance = todo!("translate CallExpression at Kotlin line 407");
        todo!("translate BinaryExpression at Kotlin line 425");
    }

    pub fn class_has_nested_class_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 430");
    }

    pub fn class_has_nested_type_param_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 443");
    }

    pub fn class_has_nested_ctor_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 456");
    }

    pub fn class_has_nested_ctor_param_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 474");
    }

    pub fn class_has_nested_function_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 492");
    }

    pub fn class_has_nested_field_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 512");
    }

    pub fn class_has_nested_property_getter_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 533");
    }

    pub fn class_has_nested_property_setter_annotation(&self) {
        todo!("translate CallExpression at Kotlin line 554");
    }

    pub fn enum_has_nested_class(&self) {
        todo!("translate CallExpression at Kotlin line 576");
    }
}
