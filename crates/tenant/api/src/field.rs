// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/reflect/Field.kt
use std::collections::{HashMap, HashSet};
use crate::input_like::FieldPresenceProbe;
use crate::grt::GRT;
use crate::input_like::InputLike;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 8
pub trait Field<Parent> {
    fn name(&self) -> String;
    fn containing_type(&self) -> Type<Parent>;
}

// Kotlin line 18
pub fn is_present<Parent>(receiver: Parent, field: Field<Parent>) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 28").unwrap_or_else(|| false) }
