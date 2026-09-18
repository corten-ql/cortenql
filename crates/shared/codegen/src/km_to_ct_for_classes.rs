// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/ct/KmToCtForClasses.kt
use std::collections::{HashMap, HashSet};
use crate::common_utils::DEFAULT_IMPLS;
use crate::common_utils::INVISIBLE;
use crate::names::JavaBinaryName;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::common_utils::VISIBLE;
use crate::common_utils::name;

// Kotlin line 35
pub fn km_to_ct_interface(receiver: CtGenContext, km_class_wrapper: KmClassWrapper, outer: Option<KmClassWrapper>) -> CtClass {
    if outer != None {
        todo!("map exception to Result at Kotlin line 41");
    };
    let result = get_class(km_class_wrapper.km_class.km_name.as_java_binary_name);
    result.class_file.access_flags = (todo!("translate BinaryExpression at Kotlin line 45"));
    todo!("translate SafeQualifiedExpression at Kotlin line 46");
    todo!("translate SafeQualifiedExpression at Kotlin line 49");
    result.add_elements_from_km(self, km_class_wrapper);
    return result;
}

// Kotlin line 56
pub fn km_to_ct_class(receiver: CtGenContext, km_class_wrapper: KmClassWrapper) -> CtClass {
    let result = get_class(km_class_wrapper.km_class.km_name.as_java_binary_name);
    result.class_file.access_flags = km_class_wrapper.km_class.jvm_access_flags;
    todo!("translate SafeQualifiedExpression at Kotlin line 59");
    todo!("translate SafeQualifiedExpression at Kotlin line 62");
    result.add_elements_from_km(self, km_class_wrapper);
    return result;
}

// Kotlin line 71
fn add_elements_from_km(receiver: CtClass, ctx: CtGenContext, km_class_wrapper: KmClassWrapper) {
    self.apply_supers(ctx, km_class_wrapper);
    todo!("translate WhenExpression at Kotlin line 77");
}

// Kotlin line 92
pub fn apply_supers(receiver: CtClass, ctx: CtGenContext, km_class_wrapper: KmClassWrapper) {
    let interface_class_types = vec![];
    let mut super_class_type: Option<ClassType> = None;
    todo!("translate ForExpression at Kotlin line 98");
    generic_signature = SignatureAttribute::ClassSignature::new(vec![], super_class_type, interface_class_types.to_typed_array())::encode();
}

// Kotlin line 119
fn use_default_impls(receiver: CtClass, ctx: CtGenContext, iface: CtClass, iface_type_args: Vec<TypeArgument>, km_class_wrapper: KmClassWrapper) {
    self.add_interface(iface);
    let default_impls = ctx.get_class_or_null(JavaBinaryName::new(iface.name + todo!("translate StringTemplateExpression at Kotlin line 177") + DEFAULT_IMPLS));
    if default_impls == None { return };
    let default_impls_name = CtName::new(default_impls.name)::to_string();
    let type_params = todo!("translate SafeQualifiedExpression at Kotlin line 182").unwrap_or_else(|| empty_array());
    if type_params.len() != iface_type_args.len() {
        todo!("map exception to Result at Kotlin line 184");
    };
    let type_variables_to_args = type_params.todo!("translate CallExpression at Kotlin line 189").to_map();
    todo!("translate ForExpression at Kotlin line 192");
}

// Kotlin line 276
pub fn add_class_function_from_km(receiver: CtClass, ctx: CtGenContext, fn_wrapper: KmFunctionWrapper) {
    if self.is_interface {
        todo!("map exception to Result at Kotlin line 285");
    };
    fn_wrapper.check_abstract();
    let param_types = fn_wrapper.jvm_value_parameters.todo!("translate CallExpression at Kotlin line 291").to_typed_array();
    ctx.todo!("translate CallExpression at Kotlin line 295");
    self.add_default_method_if_necessary(ctx, fn_wrapper);
}

// Kotlin line 327
fn add_bridged_class_function(receiver: CtClass, ctx: CtGenContext, bridge_to: CtMethod, param_types: Vec<CtClass>, fn_wrapper: KmFunctionWrapper, additional_return_type: Option<KmType>) {
    let bridge_body = if fn_wrapper.bridge_body != None {
        fn_wrapper.bridge_body;
    } else { if fn_wrapper.bridge_parameters == set_of(-1) {
        todo!("translate PostfixExpression at Kotlin line 349");
    } else {
        bridge_method_body(bridge_to, fn_wrapper.bridge_parameters);
    } };
    let bridge_return_type = if fn_wrapper.bridge_parameters.contains(-1) {
        todo!("translate SafeQualifiedExpression at Kotlin line 356").unwrap_or_else(|| ctx.get_class(Ct::object));
    } else {
        bridge_to.return_type;
    };
    let bridge_param_types = param_types.todo!("translate CallExpression at Kotlin line 363").to_typed_array();
    let synth_bridge = CtNewMethod::make(todo!("translate BinaryExpression at Kotlin line 372"), bridge_return_type, fn_wrapper.function.name, bridge_param_types, empty_array(), None, self);
    ctx.add_compilable(bridge_body, synth_bridge);
    self.add_method(synth_bridge);
}

// Kotlin line 390
fn add_interface_function_from_km(receiver: CtClass, ctx: CtGenContext, fn_wrapper: KmFunctionWrapper) {
    if !self.is_interface {
        todo!("map exception to Result at Kotlin line 401");
    };
    fn_wrapper.check_abstract();
    ctx.todo!("translate CallExpression at Kotlin line 405");
    self.add_default_method_if_necessary(ctx, fn_wrapper);
}

// Kotlin line 449
fn add_default_method_if_necessary(receiver: CtClass, ctx: CtGenContext, fn_wrapper: KmFunctionWrapper) {
    let defaults_count = fn_wrapper.function.value_parameters.todo!("translate CallExpression at Kotlin line 458");
    let default_values = fn_wrapper.default_param_values;
    if default_values.len() != defaults_count {
        let msg = todo!("translate StringTemplateExpression at Kotlin line 461");
        todo!("map exception to Result at Kotlin line 462");
    };
    if defaults_count == 0 {
        return;
    };
    let default_name = todo!("translate StringTemplateExpression at Kotlin line 467");
    ctx.todo!("translate CallExpression at Kotlin line 468");
}

// Kotlin line 515
pub fn add_constructor_from_km(receiver: CtClass, ctx: CtGenContext, km_ctor_wrapper: KmConstructorWrapper) {
    let cp = self.class_file.const_pool;
    let param_types = km_ctor_wrapper.constructor.value_parameters.todo!("translate CallExpression at Kotlin line 521").to_typed_array();
    let label = todo!("translate StringTemplateExpression at Kotlin line 523");
    let ctor_body = if km_ctor_wrapper.super_call == None {
        todo!("translate PostfixExpression at Kotlin line 526");
    } else {
        todo!("translate StringTemplateExpression at Kotlin line 528");
    };
    let visible_annotations = km_ctor_wrapper.annotations_attribute(cp, VISIBLE);
    let invisible_annotations = km_ctor_wrapper.annotations_attribute(cp, INVISIBLE);
    ctx.todo!("translate CallExpression at Kotlin line 533");
    let defaults_count = km_ctor_wrapper.constructor.value_parameters.todo!("translate CallExpression at Kotlin line 555");
    let default_values = km_ctor_wrapper.default_param_values;
    if default_values.len() != defaults_count {
        let msg = todo!("translate StringTemplateExpression at Kotlin line 560");
        todo!("map exception to Result at Kotlin line 561");
    };
    if 0 < defaults_count {
        ctx.todo!("translate CallExpression at Kotlin line 564");
    } else { if km_ctor_wrapper.gen_synthetic_accessor {
        ctx.todo!("translate CallExpression at Kotlin line 584");
    } };
    ctx.todo!("translate CallExpression at Kotlin line 606");
}

// Kotlin line 635
pub fn set_additional_info_from_km(receiver: CtMethod, fn_wrapper: KmFunctionWrapper, cp: ConstPool) {
    let is_default_impls = self.declaring_class.name.ends_with(DEFAULT_IMPLS);
    self.generic_signature = todo!("translate WhenExpression at Kotlin line 643");
    todo!("translate SafeQualifiedExpression at Kotlin line 649");
    let nullability_annotation = fn_wrapper.function.jvm_return_type.return_nullability_annotation;
    let needs_nullability_annotation = nullability_annotation != None;
    let inviz = fn_wrapper.annotations_attribute(cp, INVISIBLE, needs_nullability_annotation);
    todo!("translate SafeQualifiedExpression at Kotlin line 653");
    todo!("translate SafeQualifiedExpression at Kotlin line 654");
    let value_params = todo!("translate WhenExpression at Kotlin line 658");
    todo!("translate SafeQualifiedExpression at Kotlin line 662");
}

// Kotlin line 667
fn copy_annotations(receiver: CtMethod, from: CtMethod, cp: ConstPool, param_annotations_transformer: Box<dyn Fn(Inferred) -> Option<Inferred>>) {
    from.method_info.attributes.todo!("translate CallExpression at Kotlin line 672");
}

// Kotlin line 687
fn copy_generic_signature(receiver: CtMethod, from: CtMethod, type_variables_to_args: HashMap<String, TypeArgument>, param_type_transformer: Box<dyn Fn(Inferred) -> Option<Inferred>>) {
    if from.generic_signature == None { return };
    let to_copy = SignatureAttribute::to_method_signature(from.generic_signature);
    let param_types = todo!("translate SafeQualifiedExpression at Kotlin line 704").unwrap_or_else(|| to_copy.parameter_types);
    self.generic_signature = SignatureAttribute::MethodSignature::new(to_copy.type_parameters.todo!("translate CallExpression at Kotlin line 710").to_typed_array(), param_types.todo!("translate CallExpression at Kotlin line 711").to_typed_array(), to_copy.return_type.replace_type_variables(type_variables_to_args), to_copy.exception_types)::encode();
}

// Kotlin line 717
fn replace_type_variables(receiver: Type, type_variables_to_args: HashMap<String, TypeArgument>) -> Type {
    if todo!("translate IsExpression at Kotlin line 724") && type_variables_to_args.is_not_empty() {
        return SignatureAttribute::ClassType::new(self.name, todo!("translate SafeQualifiedExpression at Kotlin line 727"));
    };
    return self;
}

// Kotlin line 741
fn get_or_create_default_impls(receiver: CtGenContext, iface: CtClass) -> CtClass {
    let existing = self.get_class_or_null(JavaBinaryName::new(iface.name + todo!("translate StringTemplateExpression at Kotlin line 742") + DEFAULT_IMPLS));
    if existing != None { return existing };
    let default_impls = iface.make_nested_class_fixed(DEFAULT_IMPLS, todo!("translate BinaryExpression at Kotlin line 745"));
    default_impls.class_file.add_attribute(AnnotationsAttribute::new(default_impls.class_file.const_pool, AnnotationsAttribute::visible_tag)::todo!("translate CallExpression at Kotlin line 747"));
    return default_impls;
}

// Kotlin line 758
fn default_method_body(fn_wrapper: KmFunctionWrapper, default_values: HashMap<JavaIdName, String>, num_params_for_default: i32) -> Inferred { todo!("translate CallExpression at Kotlin line 775") }

// Kotlin line 804
fn default_constructor_body(ctor_wrapper: KmConstructorWrapper, default_values: HashMap<JavaIdName, String>, primary_constructor_body: String) -> String {
    let first_bitmask_position = 1 + ctor_wrapper.constructor.value_parameters.len();
    return todo!("translate CallExpression at Kotlin line 824");
}

// Kotlin line 835
fn synth_accessor_ctor_body(ctor_wrapper: KmConstructorWrapper) -> String { todo!("translate CallExpression at Kotlin line 836") }

// Kotlin line 851
fn cast_expr(cast_to: CtClass) -> String { todo!("translate CallExpression at Kotlin line 852") }

// Kotlin line 858
fn bridge_method_body(bridge_to: CtMethod, bridge_parameters: HashSet<i32>) -> String { todo!("translate CallExpression at Kotlin line 865") }

// Kotlin line 891
fn default_values_code_block(value_params: Vec<KmValueParameter>, default_values: HashMap<JavaIdName, String>, first_param_position: i32, first_bitmask_position: i32) -> Inferred { todo!("translate CallExpression at Kotlin line 905") }

// Kotlin line 933
fn default_bitmask_count(num_params: i32) -> i32 { (num_params + BITS_IN_INT - 1) / BITS_IN_INT }

// Kotlin line 939
fn check_abstract(receiver: KmFunctionWrapper) {
    let is_abstract = (function.modality == Modality::abstract_);
    if is_abstract && body != None {
        todo!("map exception to Result at Kotlin line 943");
    };
    if !is_abstract && body == None {
        todo!("map exception to Result at Kotlin line 949");
    };
}

// Kotlin line 953
fn get_ct_param_types(receiver: KmFunctionWrapper, ctx: CtGenContext) -> Inferred { jvm_value_parameters.todo!("translate CallExpression at Kotlin line 953") }

// Kotlin line 955
pub const BITS_IN_INT: i32 = 32;
