// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/FieldValue.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub trait FieldValue<T> {
    fn is_error(&self) -> bool;
    fn get(&self) -> T;
}

pub struct FieldValue_Companion {

}

impl FieldValue_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of_value<T>(&self, value: T) -> FieldValue<T> {
        return FieldValueImpl::new(value);
    }

    pub fn of_error(&self, error: KotlinError) -> FieldValue<!> {
        return FieldErrorValueImpl::new(error);
    }
}

// Kotlin line 38
pub struct FieldValueImpl<T> {
    value: T,
    pub is_error: bool,
}

impl<T> FieldValueImpl<T> {
    pub fn new(value: T) -> Self {
        Self { value, is_error: false }
    }

    pub fn get(&self) -> Inferred { self.value }
}

// Kotlin line 46
pub struct FieldErrorValueImpl<T> {
    error: KotlinError,
    pub is_error: bool,
}

impl<T> FieldErrorValueImpl<T> {
    pub fn new(error: KotlinError) -> Self {
        Self { error, is_error: true }
    }

    pub fn get(&self) -> T {
        todo!("map exception to Result at Kotlin line 53");
    }
}
