// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/reflect/CompositeField.kt
use std::collections::{HashMap, HashSet};
use crate::grt::GRT;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 6
pub trait CompositeField<Parent, UnwrappedType> {
    fn type_(&self) -> Type<UnwrappedType>;
}
