// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/CtUtils.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::DEFAULT_IMPLS;
use crate::names::JavaBinaryName;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;

// Kotlin line 49
pub fn annotation(receiver: ConstPool, jvm_fqn: String) -> Inferred { CtAnnotation::new(jvm_fqn, self) }

// Kotlin line 51
pub fn annotations(receiver: ConstPool, viz: bool, annotations: String) -> AnnotationsAttribute {
    let tag = if viz { AnnotationsAttribute::visible_tag } else { AnnotationsAttribute::invisible_tag };
    let result = AnnotationsAttribute::new(self, tag);
    annotations.todo!("translate CallExpression at Kotlin line 57");
    return result;
}

// Kotlin line 63
pub fn annotations(receiver: ConstPool, viz: bool, parameter_annotations: Vec<Vec<String>>) -> ParameterAnnotationsAttribute {
    let tag = if viz { ParameterAnnotationsAttribute::visible_tag } else { ParameterAnnotationsAttribute::invisible_tag };
    let param_annotations = parameter_annotations.todo!("translate CallExpression at Kotlin line 70").to_typed_array();
    return ParameterAnnotationsAttribute::new(self, tag)::todo!("translate CallExpression at Kotlin line 73");
}

// Kotlin line 78
pub fn as_ct_annotation(receiver: CtClass, metadata: Metadata) -> CtAnnotation {
    let cp = class_file.const_pool;
    todo!("translate NamedFunction at Kotlin line 81");
    todo!("translate NamedFunction at Kotlin line 84");
    return cp.annotation("kotlin.Metadata".to_owned()).todo!("translate CallExpression at Kotlin line 86");
}

// Kotlin line 100
pub fn jvm_access_flags() -> Inferred { todo!("property initialization at Kotlin line 100") }

// Kotlin line 108
pub fn jvm_access_flags() -> Inferred { todo!("property initialization at Kotlin line 108") }

// Kotlin line 116
pub fn jvm_access_flags() -> Inferred { todo!("property initialization at Kotlin line 116") }

// Kotlin line 119
pub fn jvm_access_flags() -> Inferred { todo!("property initialization at Kotlin line 119") }

// Kotlin line 122
pub fn get_class(receiver: ClassPool, ct_name: CtName) -> Inferred { self.get(ct_name.to_string()) }

// Kotlin line 124
pub fn as_ct_annotation(receiver: ConstPool, km_annotation: KmAnnotation) -> CtAnnotation {
    let result = CtAnnotation::new(KmName::new(km_annotation.class_name)::as_java_binary_name::to_string(), self);
    todo!("translate ForExpression at Kotlin line 126");
    return result;
}

// Kotlin line 132
fn as_ct_member_value(receiver: ConstPool, arg: KmAnnotationArgument) -> MemberValue { todo!("translate WhenExpression at Kotlin line 133") }

// Kotlin line 164
pub fn nullability_param_annotations_attribute(param_types: Vec<KmType>, cp: ConstPool) -> Option<ParameterAnnotationsAttribute> {
    let annotations = param_types.todo!("translate CallExpression at Kotlin line 173");
    if annotations.todo!("translate CallExpression at Kotlin line 174") {
        return cp.annotations(false, annotations);
    };
    return None;
}

// Kotlin line 182
pub fn as_ct_name() -> CtName { todo!("property initialization at Kotlin line 182") }

// Kotlin line 185
pub fn as_jvm_name() -> String { todo!("property initialization at Kotlin line 185") }

// Kotlin line 189
pub const AT_NULLABLE: &'static str = "org.jetbrains.annotations.Nullable";

// Kotlin line 190
pub const AT_NOT_NULL: &'static str = "org.jetbrains.annotations.NotNull";

// Kotlin line 191
pub fn return_nullability_annotation() -> Inferred { todo!("property initialization at Kotlin line 191") }

// Kotlin line 196
pub fn nullability_annotation() -> Inferred { todo!("property initialization at Kotlin line 196") }

// Kotlin line 201
pub fn km_name() -> KmName { todo!("property initialization at Kotlin line 201") }

// Kotlin line 203
pub fn zero_value_expression() -> String { todo!("property initialization at Kotlin line 203") }

// Kotlin line 213
pub fn java_return_type_name() -> CtName { todo!("property initialization at Kotlin line 213") }

// Kotlin line 216
pub fn java_return_type_name() -> CtName { todo!("property initialization at Kotlin line 216") }

// Kotlin line 221
pub fn jvm_signature() -> String { todo!("property initialization at Kotlin line 221") }

// Kotlin line 230
pub fn default_impls_jvm_signature(receiver: KmFunctionWrapper, default_impls_class: CtClass) -> String { SignatureAttribute::MethodSignature::new(None, default_impls_jvm_value_parameters(default_impls_class).todo!("translate CallExpression at Kotlin line 234").to_typed_array(), function.jvm_return_type.jvm_return_signature, None)::encode() }

// Kotlin line 239
pub fn jvm_signature() -> String { todo!("property initialization at Kotlin line 239") }

// Kotlin line 248
pub fn field_jvm_signature() -> String { todo!("property initialization at Kotlin line 248") }

// Kotlin line 257
pub fn java_primitive_name() -> Option<CtName> { todo!("property initialization at Kotlin line 257") }

// Kotlin line 279
pub fn km_to_jvm_boxed_name(km_name: KmName) -> String { todo!("translate WhenExpression at Kotlin line 288") }

// Kotlin line 309
pub fn jvm_return_signature() -> Type { todo!("property initialization at Kotlin line 309") }

// Kotlin line 316
pub fn jvm_signature() -> Type { todo!("property initialization at Kotlin line 316") }

// Kotlin line 320
pub fn jvm_boxed_signature() -> Type { todo!("property initialization at Kotlin line 320") }

// Kotlin line 334
pub fn jvm_class_type() -> ClassType { todo!("property initialization at Kotlin line 334") }

// Kotlin line 340
pub fn jvm_type_args_signatures() -> Vec<TypeArgument> { todo!("property initialization at Kotlin line 340") }

// Kotlin line 356
pub fn default_impls_jvm_value_parameters(receiver: KmFunctionWrapper, default_impls_class: CtClass) -> Vec<KmValueParameter> {
    let interface_name = default_impls_class.name.remove_suffix(todo!("translate StringTemplateExpression at Kotlin line 357") + DEFAULT_IMPLS);
    let this_param = KmValueParameter::new(format!("\{}", this))::todo!("translate CallExpression at Kotlin line 359");
    return vec![this_param] + jvm_value_parameters;
}

// Kotlin line 365
pub fn inner_classes_attribute() -> Option<InnerClassesAttribute> { todo!("property initialization at Kotlin line 365") }

// Kotlin line 374
#[derive(Debug, Clone, PartialEq)]
pub struct NestEdge {
    pub nested: CtClass,
    pub nesting: CtClass,
    pub nested_name: String,
    pub access_flags: i32,
}

impl NestEdge {
    pub fn new(nested: CtClass, nesting: CtClass, nested_name: String, access_flags: i32) -> Self {
        Self { nested, nesting, nested_name, access_flags }
    }

    pub fn write(&self, attr: InnerClassesAttribute) {
        attr.append(self.nested.name, self.nesting.name, self.nested_name, self.access_flags);
    }
}

// Kotlin line 390
pub fn nest_edges() -> Vec<NestEdge> { todo!("property initialization at Kotlin line 390") }

// Kotlin line 409
pub fn nesting_edge() -> Option<NestEdge> { todo!("property initialization at Kotlin line 409") }

// Kotlin line 413
pub fn nested_edges() -> Vec<NestEdge> { todo!("property initialization at Kotlin line 413") }

// Kotlin line 417
pub fn refs() -> HashSet<JavaBinaryName> { todo!("property initialization at Kotlin line 417") }

// Kotlin line 420
pub fn java_binary_name() -> JavaBinaryName { todo!("property initialization at Kotlin line 420") }
