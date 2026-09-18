// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/internal/ReflectionLoaderImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::reflection_loader::MissingReflection;
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_tenant_api::type_::Type;

// Kotlin line 8
pub struct ReflectionLoaderImpl {
    grt_classfor_name: Box<dyn Fn(String) -> KClass<KotlinAny>>,
}

impl ReflectionLoaderImpl {
    pub fn new(grt_classfor_name: Box<dyn Fn(String) -> KClass<KotlinAny>>) -> Self {
        Self { grt_classfor_name }
    }

    pub fn reflection_for(&self, name: String) -> Type<KotlinAny> {
        let cls = todo!("translate TryExpression at Kotlin line 10");
        let obj = cls.object_instance.unwrap_or_else(|| todo!("map exception to Result at Kotlin line 16"));
        if todo!("translate IsExpression at Kotlin line 17") {
            todo!("map exception to Result at Kotlin line 18");
        };
        return obj;
    }

    pub fn get_grtk_class_for(&self, name: String) -> KClass<KotlinAny> {
        return grt_classfor_name(name);
    }
}
