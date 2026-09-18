// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/FieldImpl.kt
use std::collections::{HashMap, HashSet};
use crate::field::Field;
use crate::type_::Type;
use crate::grt::GRT;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 8
pub struct FieldImpl<Parent> {
    pub name: String,
    pub containing_type: Type<Parent>,
}

impl<Parent> FieldImpl<Parent> {
    pub fn new(name: String, containing_type: Type<Parent>) -> Self {
        Self { name, containing_type }
    }
}
