// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/reflect/Type.kt
use std::collections::{HashMap, HashSet};
use crate::grt::GRT;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 7
pub trait Type<T> {
    fn name(&self) -> String;
    fn kcls(&self) -> KClass<T>;
}

pub struct Type_Companion {

}

impl Type_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_class<T>(&self, cls: KClass<T>) -> Type<T> { todo!("translate ObjectLiteralExpression at Kotlin line 22") }
}

// Kotlin line 40
pub trait TypeFields<T> {

}
