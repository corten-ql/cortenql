// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/CompositeFieldImpl.kt
use std::collections::{HashMap, HashSet};
use crate::composite_field::CompositeField;
use crate::type_::Type;
use crate::grt::GRT;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 8
pub struct CompositeFieldImpl<Parent, UnwrappedType> {
    pub name: String,
    pub containing_type: Type<Parent>,
    pub type_: Type<UnwrappedType>,
}

impl<Parent, UnwrappedType> CompositeFieldImpl<Parent, UnwrappedType> {
    pub fn new(name: String, containing_type: Type<Parent>, type_: Type<UnwrappedType>) -> Self {
        Self { name, containing_type, type_ }
    }
}
