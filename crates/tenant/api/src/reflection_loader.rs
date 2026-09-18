// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ReflectionLoader.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 7
pub const GRT_PACKAGE_PREFIX: &'static str = "viaduct.api.grts";

// Kotlin line 11
pub trait ReflectionLoader {
    fn reflection_for(&self, name: String) -> Type<KotlinAny>;
    fn get_grtk_class_for(&self, name: String) -> KClass<KotlinAny>;
}

// Kotlin line 29
pub struct MissingReflection {
    pub name: String,
    pub reason: String,
    pub cause: Option<KotlinError>,
    pub message: String,
}

impl MissingReflection {
    pub fn new(name: String, reason: String, cause: Option<KotlinError>) -> Self {
        Self { name, reason, cause, message: format!("Missing reflection for type {}: {}", name, reason) }
    }
}
