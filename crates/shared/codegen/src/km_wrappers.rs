// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmWrappers.kt
use std::collections::{HashMap, HashSet};
use crate::names::JavaBinaryName;
use crate::names::JavaIdName;
use crate::names::KmName;

// Kotlin line 27
pub struct KmWrapper {
    pub annotations: HashSet<(KmAnnotation, bool)>,
}

impl KmWrapper {
    pub fn new(annotations: HashSet<(KmAnnotation, bool)>) -> Self {
        Self { annotations }
    }

    pub fn annotations_attribute(&self, cp: ConstPool, visible: bool, not_null: bool) -> Option<AnnotationsAttribute> {
        let annotations_to_add = self.annotations.todo!("translate CallExpression at Kotlin line 35");
        if annotations_to_add.is_empty() && !not_null { return None };
        let tag = if visible { AnnotationsAttribute::visible_tag } else { AnnotationsAttribute::invisible_tag };
        let annotations_attribute = AnnotationsAttribute::new(cp, tag);
        todo!("translate ForExpression at Kotlin line 39");
        return annotations_attribute;
    }
}

// Kotlin line 46
pub struct KmClassTree {
    pub cls: KmClassWrapper,
    pub nested: Vec<KmClassTree>,
}

impl KmClassTree {
    pub fn new(cls: KmClassWrapper, nested: Vec<KmClassTree>) -> Self {
        Self { cls, nested }
    }

    pub fn flatten(&self) -> Vec<KmClassWrapper> { self.nested.todo!("translate CallExpression at Kotlin line 57") }

    pub fn map_with_outer<T>(&self, fn_: Box<dyn Fn(KmClassTree, Option<KmClassTree>) -> T>) -> Vec<T> {
        todo!("translate NamedFunction at Kotlin line 64");
        return loop_(self, None);
    }
}

// Kotlin line 76
pub fn flatten(receiver: Vec<KmClassTree>) -> Vec<KmClassWrapper> { todo!("translate CallExpression at Kotlin line 80") }

// Kotlin line 82
pub fn map_with_outer<T>(receiver: Vec<KmClassTree>, fn_: Box<dyn Fn(KmClassTree, Option<KmClassTree>) -> T>) -> Vec<T> { todo!("translate CallExpression at Kotlin line 86") }

// Kotlin line 88
pub struct KmClassWrapper {
    pub km_class: KmClass,
    pub constructors: Vec<KmConstructorWrapper>,
    pub functions: Vec<KmFunctionWrapper>,
    pub properties: Vec<KmPropertyWrapper>,
    pub annotations: HashSet<(KmAnnotation, bool)>,
    pub tier: i32,
    pub class_initializer_body: Option<String>,
    pub refs: HashSet<KmName>,
    pub as_tree: KmClassTree,
}

impl KmClassWrapper {
    pub fn new(km_class: KmClass, constructors: Vec<KmConstructorWrapper>, functions: Vec<KmFunctionWrapper>, properties: Vec<KmPropertyWrapper>, annotations: HashSet<(KmAnnotation, bool)>, tier: i32, class_initializer_body: Option<String>) -> Self {
        Self { km_class, constructors, functions, properties, annotations, tier, class_initializer_body, refs: todo!("derive property at Kotlin line 97"), as_tree: todo!("derive property at Kotlin line 129") }
    }
}

// Kotlin line 133
pub struct KmConstructorWrapper {
    pub constructor: KmConstructor,
    pub body: Option<String>,
    pub super_call: Option<String>,
    pub default_param_values: HashMap<JavaIdName, String>,
    pub annotations: HashSet<(KmAnnotation, bool)>,
    visible_parameter_annotations: HashMap<JavaIdName, Vec<KmAnnotation>>,
    pub gen_synthetic_accessor: bool,
    pub refs: HashSet<KmName>,
}

impl KmConstructorWrapper {
    pub fn new(constructor: KmConstructor, body: Option<String>, super_call: Option<String>, default_param_values: HashMap<JavaIdName, String>, annotations: HashSet<(KmAnnotation, bool)>, visible_parameter_annotations: HashMap<JavaIdName, Vec<KmAnnotation>>, gen_synthetic_accessor: bool) -> Self {
        Self { constructor, body, super_call, default_param_values, annotations, visible_parameter_annotations, gen_synthetic_accessor, refs: todo!("derive property at Kotlin line 142") }
    }

    pub fn visible_parameter_annotations_attribute(&self, cp: ConstPool) -> Option<ParameterAnnotationsAttribute> {
        let annotations = self.constructor.value_parameters.todo!("translate CallExpression at Kotlin line 171").to_typed_array();
        if annotations.todo!("translate CallExpression at Kotlin line 176") {
            return ParameterAnnotationsAttribute::new(cp, ParameterAnnotationsAttribute::visible_tag)::todo!("translate CallExpression at Kotlin line 177");
        };
        return None;
    }
}

// Kotlin line 185
pub trait KmFunctionWrapper {
    fn fn_(&self) -> KmFunction;
    fn body(&self) -> Option<String> { None }
    fn default_param_values(&self) -> HashMap<JavaIdName, String> { HashMap::new() }
    fn annotations(&self) -> HashSet<(KmAnnotation, bool)> { HashSet::new() }
    fn bridge_parameters(&self) -> HashSet<i32> { HashSet::new() }
    fn bridge_return_type(&self) -> Option<KmType> { None }
    fn bridge_body(&self) -> Option<String> { None }
    fn additional_bridge_return_types(&self) -> Vec<KmType> { vec![] }
    fn function(&self) -> KmFunction;
    fn jvm_desc(&self) -> String { jvm_method_desc(self.jvm_value_parameters, self.fn_.jvm_return_type) }
    fn refs(&self) -> HashSet<KmName> { self.fn_.refs + self.annotations.refs }
    fn jvm_value_parameters(&self) -> Vec<KmValueParameter> { self.fn_.value_parameters }
    fn build(&self) -> KmFunction { self.function.todo!("translate CallExpression at Kotlin line 263") }
}

// Kotlin line 268
pub struct KmPropertyWrapper {
    pub property: KmProperty,
    pub input_type: KmType,
    pub getter: KmFunctionWrapper,
    pub setter: Option<KmFunctionWrapper>,
    pub default_value: Option<String>,
    pub constructor_property: bool,
    pub static_: bool,
    pub annotations: HashSet<(KmAnnotation, bool)>,
    pub getter_name: Inferred,
    pub setter_name: Inferred,
    pub refs: HashSet<KmName>,
}

impl KmPropertyWrapper {
    pub fn new(property: KmProperty, input_type: KmType, getter: KmFunctionWrapper, setter: Option<KmFunctionWrapper>, default_value: Option<String>, constructor_property: bool, static_: bool, annotations: HashSet<(KmAnnotation, bool)>) -> Self {
        Self { property, input_type, getter, setter, default_value, constructor_property, static_, annotations, getter_name: getter.function.name, setter_name: todo!("translate SafeQualifiedExpression at Kotlin line 279"), refs: getter.refs + (todo!("translate SafeQualifiedExpression at Kotlin line 283").unwrap_or_else(|| HashSet::new())) + annotations.refs }
    }

    pub fn has_backing_field(&self) -> Inferred { has_backing_field(self.getter, self.setter, self.static_) }
}

pub struct KmPropertyWrapper_Companion {

}

impl KmPropertyWrapper_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn has_backing_field(&self, getter: KmFunctionWrapper, setter: Option<KmFunctionWrapper>, static_: bool) -> bool {
        if getter.body == None { return true };
        if setter != None && setter.body == None { return true };
        return static_;
    }
}

// Kotlin line 306
pub trait ExternalClassWrapper {
    fn name(&self) -> JavaBinaryName;
    fn is_interface(&self) -> bool { false }
    fn nested(&self) -> Vec<Nested> { vec![] }
}

pub struct ExternalClassWrapper_Nested {
    pub nested_name: JavaIdName,
    pub flags: i32,
    pub nested: Vec<Nested>,
    pub has_instance_field: bool,
}

impl ExternalClassWrapper_Nested {
    pub fn new(nested_name: JavaIdName, flags: i32, nested: Vec<Nested>, has_instance_field: bool) -> Self {
        Self { nested_name, flags, nested, has_instance_field }
    }
}
