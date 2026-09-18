// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/types/InputLike.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 5
pub trait InputLike {

}

// Kotlin line 15
pub trait FieldPresenceProbe {
    fn is_field_present(&self, field_name: String) -> bool;
}
