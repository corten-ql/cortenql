// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/CustomClassBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::km_wrappers::KmClassTree;
use crate::km_wrappers::KmClassWrapper;
use crate::km_wrappers::KmConstructorWrapper;
use crate::km_wrappers::KmFunctionWrapper;
use crate::km_wrappers::KmPropertyWrapper;
use crate::shared_utils::is_java_primitive;
use crate::shared_utils::simple_name;
use crate::names::JavaIdName;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;

// Kotlin line 36
pub struct CustomClassBuilder {
    km_kind: ClassKind,
    pub km_name: KmName,
    class_annotations: HashSet<(KmAnnotation, bool)>,
    is_nested: bool,
    is_data_class: bool,
    tier: i32,
    pub km_type: Inferred,
    supertypes: Inferred,
    constructors: Inferred,
    functions: Inferred,
    properties: Inferred,
    nested_classes: Inferred,
    enum_entries: Inferred,
    companion_object_name: Option<String>,
    class_initializer_body: Option<String>,
}

impl CustomClassBuilder {
    pub fn new(km_kind: ClassKind, km_name: KmName, class_annotations: HashSet<(KmAnnotation, bool)>, is_nested: bool, is_data_class: bool, tier: i32) -> Self {
        Self { km_kind, km_name, class_annotations, is_nested, is_data_class, tier, km_type: km_name.as_type(), supertypes: vec![], constructors: vec![], functions: vec![], properties: vec![], nested_classes: vec![], enum_entries: vec![], companion_object_name: None, class_initializer_body: None }
    }

    pub fn build(&self) -> KmClassTree { build_internal(None) }

    fn build_internal(&self, containing_class: Option<KmClassWrapper>) -> KmClassTree {
        if self.is_nested && containing_class == None {
            todo!("map exception to Result at Kotlin line 72");
        } else { if !self.is_nested && containing_class != None {
            todo!("map exception to Result at Kotlin line 74");
        } };
        let km_class = KmClass::new()::todo!("translate CallExpression at Kotlin line 80");
        self.constructors.todo!("translate CallExpression at Kotlin line 103");
        self.functions.todo!("translate CallExpression at Kotlin line 106");
        self.properties.todo!("translate CallExpression at Kotlin line 109");
        if self.enum_entries.is_not_empty() {
            km_class.enum_entries.add_all(self.enum_entries);
        };
        let cls = KmClassWrapper::new(km_class, self.constructors, self.functions, self.properties, self.class_annotations, self.tier, self.class_initializer_body);
        let nested = self.nested_classes.todo!("translate CallExpression at Kotlin line 129");
        return KmClassTree::new(cls, nested);
    }

    fn add_object_boilerplate(&self) {
        self.constructors.add(KmConstructorWrapper::new(KmConstructor::new()::todo!("translate CallExpression at Kotlin line 141"), "{}".to_owned()));
    }

    pub fn add_supertype(&self, km_type: KmType) -> CustomClassBuilder {
        self.supertypes.add(km_type);
        return self;
    }

    pub fn add_constructor(&self, constructor: KmConstructor, super_call: Option<String>, body: Option<String>, default_param_values: HashMap<JavaIdName, String>, annotations: HashSet<(KmAnnotation, bool)>, visible_parameter_annotations: HashMap<JavaIdName, Vec<KmAnnotation>>, gen_synthetic_accessor: bool) -> CustomClassBuilder {
        if self.km_kind != ClassKind::class && self.km_kind != ClassKind::enum_class && self.km_kind != ClassKind::companion_object {
            todo!("map exception to Result at Kotlin line 167");
        };
        self.constructors.add(KmConstructorWrapper::new(constructor, body, super_call, default_param_values, annotations, visible_parameter_annotations, gen_synthetic_accessor));
        return self;
    }

    pub fn add_function(&self, function: KmFunction, body: Option<String>, default_param_values: HashMap<JavaIdName, String>, annotations: HashSet<(KmAnnotation, bool)>, bridge_parameters: HashSet<i32>, bridge_return_type: Option<KmType>, bridge_body: Option<String>, additional_bridge_return_types: Vec<KmType>) -> CustomClassBuilder {
        self.functions.add(KmFunctionWrapper::new(function, body, default_param_values, annotations, bridge_parameters, bridge_return_type, bridge_body, additional_bridge_return_types));
        return self;
    }

    pub fn add_suspend_function(&self, function: KmFunction, return_type_as_input_for_suspend: KmType, body: Option<String>, default_param_values: HashMap<JavaIdName, String>, annotations: HashSet<(KmAnnotation, bool)>) -> CustomClassBuilder {
        self.functions.add(KmSuspendFunctionWrapper::new(function, return_type_as_input_for_suspend, body, default_param_values, annotations));
        return self;
    }

    pub fn add_property(&self, builder: KmPropertyBuilder) -> CustomClassBuilder {
        add_property_internal(builder);
        return self;
    }

    pub fn class_initializer_body(&self, body: String) -> CustomClassBuilder {
        self.class_initializer_body = body;
        return self;
    }

    pub fn add_enum_entry(&self, entry: String) -> CustomClassBuilder {
        self.enum_entries.add_all(entry);
        return self;
    }

    pub fn add_property_internal(&self, builder: KmPropertyBuilder) -> KmPropertyWrapper {
        if self.km_kind == ClassKind::object {
            builder.static_(true);
        };
        let prop = builder.build();
        if self.km_kind != ClassKind::class && self.km_kind != ClassKind::object && self.km_kind != ClassKind::companion_object {
            todo!("map exception to Result at Kotlin line 258");
        };
        self.properties.add(prop);
        return prop;
    }

    pub fn nested_class_builder(&self, simple_name: JavaIdName, annotations: HashSet<(KmAnnotation, bool)>, kind: ClassKind) -> CustomClassBuilder {
        let nested_name = KmName::new(todo!("translate StringTemplateExpression at Kotlin line 272"));
        if self.nested_classes.todo!("translate CallExpression at Kotlin line 273") != None {
            todo!("map exception to Result at Kotlin line 274");
        };
        return CustomClassBuilder::new(kind, nested_name, annotations, true)::todo!("translate CallExpression at Kotlin line 276");
    }

    pub fn companion_object_builder(&self, annotations: HashSet<(KmAnnotation, bool)>) -> CustomClassBuilder {
        todo!("translate CallExpression at Kotlin line 282");
        let simple_name = JavaIdName::new("Companion".to_owned());
        self.companion_object_name = simple_name.to_string();
        return nested_class_builder(simple_name, annotations, ClassKind::companion_object);
    }

    pub fn add_copy_fun(&self, constructor_value_params: Vec<KmValueParameter>, is_synthesized: bool) -> CustomClassBuilder {
        let copy_fn = KmFunction::new("copy".to_owned())::todo!("translate CallExpression at Kotlin line 308");
        let default_param_values = constructor_value_params.todo!("translate CallExpression at Kotlin line 317");
        let body = todo!("translate CallExpression at Kotlin line 322");
        self.add_function(copy_fn, body, default_param_values);
        return self;
    }

    pub fn add_equals_fun(&self, properties: Vec<KmPropertyBuilder>, is_synthesized: bool) -> CustomClassBuilder {
        add_equals_fun(properties.todo!("translate CallExpression at Kotlin line 356"), is_synthesized);
        return self;
    }

    pub fn add_equals_fun(&self, properties: Vec<KmPropertyWrapper>, is_synthesized: bool) -> CustomClassBuilder {
        let equals_fn = KmFunction::new("equals".to_owned())::todo!("translate CallExpression at Kotlin line 365");
        let body = todo!("translate CallExpression at Kotlin line 379");
        self.add_function(equals_fn, body);
        return self;
    }

    pub fn add_hashcode_fun(&self, properties: Vec<KmPropertyBuilder>, is_synthesized: bool) -> CustomClassBuilder {
        add_hashcode_fun(properties.todo!("translate CallExpression at Kotlin line 428"), is_synthesized);
        return self;
    }

    pub fn add_hashcode_fun(&self, properties: Vec<KmPropertyWrapper>, is_synthesized: bool) -> CustomClassBuilder {
        let hash_code_fn = KmFunction::new("hashCode".to_owned())::todo!("translate CallExpression at Kotlin line 437");
        todo!("translate NamedFunction at Kotlin line 444");
        let body = todo!("translate CallExpression at Kotlin line 475");
        self.add_function(hash_code_fn, body);
        return self;
    }
}

// Kotlin line 488
pub struct KmSuspendFunctionWrapper {
    pub fn_: KmFunction,
    return_type_as_input_for_suspend: KmType,
    pub body: Option<String>,
    pub default_param_values: HashMap<JavaIdName, String>,
    pub annotations: HashSet<(KmAnnotation, bool)>,
    pub jvm_value_parameters: Vec<KmValueParameter>,
}

impl KmSuspendFunctionWrapper {
    pub fn new(fn_: KmFunction, return_type_as_input_for_suspend: KmType, body: Option<String>, default_param_values: HashMap<JavaIdName, String>, annotations: HashSet<(KmAnnotation, bool)>) -> Self {
        Self { fn_, return_type_as_input_for_suspend, body, default_param_values, annotations, jvm_value_parameters: todo!("translate CallExpression at Kotlin line 504") }
    }
}
