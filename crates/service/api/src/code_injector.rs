// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/CodeInjector.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 8
pub trait CodeInjector {
    fn get_provider<T>(&self, clazz: Class<T>) -> Provider<T>;
}

pub struct CodeInjector_Companion {
    pub naive: CodeInjector,
}

impl CodeInjector_Companion {
    pub fn new() -> Self {
        Self { naive: NaiveCodeInjector::new() }
    }
}

// Kotlin line 34
pub struct NaiveCodeInjector {
    pub constructor_cache: ConcurrentHashMap<Class<KotlinAny>, Constructor<KotlinAny>>,
}

impl NaiveCodeInjector {
    pub fn new() -> Self {
        Self { constructor_cache: ConcurrentHashMap::new() }
    }

    pub fn get_provider<T>(&self, clazz: Class<T>) -> Provider<T> {
        let ctor = self.constructor_cache.todo!("translate CallExpression at Kotlin line 46");
        todo!("translate AnnotatedExpression at Kotlin line 50");
    }
}
