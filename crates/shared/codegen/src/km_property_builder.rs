// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/KmPropertyBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::shared_utils::KM_UNIT_TYPE;
use crate::km_wrappers::KmFunctionWrapper;
use crate::km_wrappers::KmPropertyWrapper;
use crate::shared_utils::field_jvm_desc;
use crate::names::JavaIdName;
use crate::common_utils::name;

// Kotlin line 31
pub struct KmPropertyBuilder {
    name: JavaIdName,
    type_: KmType,
    input_type: KmType,
    is_variable: bool,
    constructor_property: bool,
    default_value: Option<String>,
    getter_body: Option<String>,
    getter_visibility: Visibility,
    setter_body: Option<String>,
    setter_visibility: Visibility,
    property_modality: Modality,
    has_constant_value: bool,
    static_: bool,
    field_annotations: HashSet<(KmAnnotation, bool)>,
    getter_annotations: HashSet<(KmAnnotation, bool)>,
    setter_annotations: HashSet<(KmAnnotation, bool)>,
}

impl KmPropertyBuilder {
    pub fn new(name: JavaIdName, type_: KmType, input_type: KmType, is_variable: bool, constructor_property: bool) -> Self {
        Self { name, type_, input_type, is_variable, constructor_property, default_value: None, getter_body: None, getter_visibility: Visibility::public, setter_body: None, setter_visibility: Visibility::public, property_modality: Modality::final_, has_constant_value: false, static_: false, field_annotations: HashSet::new(), getter_annotations: HashSet::new(), setter_annotations: HashSet::new() }
    }

    pub fn default_value(&self, value: Option<String>) -> KmPropertyBuilder {
        self.default_value = value;
        return self;
    }

    pub fn getter_body(&self, body: Option<String>) -> KmPropertyBuilder {
        self.getter_body = body;
        return self;
    }

    pub fn getter_visibility(&self, visibility: Visibility) -> KmPropertyBuilder {
        self.getter_visibility = valid(visibility);
        return self;
    }

    pub fn setter_body(&self, body: Option<String>) -> KmPropertyBuilder {
        if !self.is_variable {
            todo!("map exception to Result at Kotlin line 75");
        };
        self.setter_body = body;
        return self;
    }

    pub fn setter_visibility(&self, visibility: Visibility) -> KmPropertyBuilder {
        if !self.is_variable {
            todo!("map exception to Result at Kotlin line 83");
        };
        self.setter_visibility = valid(visibility);
        return self;
    }

    pub fn add_field_annotations(&self, annotations: HashSet<(KmAnnotation, bool)>) -> KmPropertyBuilder {
        self.field_annotations.add_all(annotations);
        return self;
    }

    pub fn add_getter_annotations(&self, annotations: HashSet<(KmAnnotation, bool)>) -> KmPropertyBuilder {
        self.getter_annotations.add_all(annotations);
        return self;
    }

    pub fn add_setter_annotations(&self, annotations: HashSet<(KmAnnotation, bool)>) -> KmPropertyBuilder {
        if !self.is_variable {
            todo!("map exception to Result at Kotlin line 101");
        };
        self.setter_annotations.add_all(annotations);
        return self;
    }

    pub fn property_modality(&self, modality: Modality) -> KmPropertyBuilder {
        self.property_modality = modality;
        return self;
    }

    pub fn has_constant_value(&self, has_constant_value: bool) -> KmPropertyBuilder {
        self.has_constant_value = has_constant_value;
        return self;
    }

    pub fn static_(&self, static_: bool) -> KmPropertyBuilder {
        self.static_ = static_;
        return self;
    }

    fn valid(&self, visibility: Visibility) -> Visibility {
        todo!("translate CallExpression at Kotlin line 132");
        return visibility;
    }

    pub fn build(&self) -> KmPropertyWrapper {
        todo!("translate SafeQualifiedExpression at Kotlin line 139");
        let property = KmProperty::new(self.name.to_string())::todo!("translate CallExpression at Kotlin line 144");
        let getter_fn = KmFunctionWrapper::new(KmFunction::new(getter_name(self.name.to_string()))::todo!("translate CallExpression at Kotlin line 186"), self.getter_body, self.getter_annotations);
        let setter_fn = if (property.setter != None) && (self.setter_body != None || self.setter_visibility != Visibility::private) {
            let setter_attributes = todo!("translate PostfixExpression at Kotlin line 201");
            KmFunctionWrapper::new(KmFunction::new(setter_name(self.name.to_string()))::todo!("translate CallExpression at Kotlin line 203"), self.setter_body, self.setter_annotations);
        } else {
            None;
        };
        property.todo!("translate CallExpression at Kotlin line 221");
        return KmPropertyWrapper::new(property, self.input_type, getter_fn, setter_fn, self.default_value, self.constructor_property, self.static_, self.field_annotations);
    }
}

pub struct KmPropertyBuilder_Companion {
    kotlin_metadata_major_version: Inferred,
}

impl KmPropertyBuilder_Companion {
    pub fn new() -> Self {
        Self { kotlin_metadata_major_version: todo!("translate ClassLiteralExpression at Kotlin line 247").java.get_annotation(todo!("translate ClassLiteralExpression at Kotlin line 247").java).metadata_version[0] }
    }
}
