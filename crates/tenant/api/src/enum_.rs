// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/Enum.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 7
pub trait Enum {

}

pub struct Enum_Companion {

}

impl Enum_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn enum_from<T>(&self, clazz: KClass<T>, value: String) -> T {
        todo!("translate TryExpression at Kotlin line 28");
    }
}
