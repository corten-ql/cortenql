// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/RootFieldCall.kt
use std::collections::{HashMap, HashSet};
use crate::root_object_field::RootObjectField;
use crate::arguments::Arguments;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub trait RootFieldCall<T> {
    fn field(&self) -> RootObjectField<KotlinAny, T, Arguments>;
    fn arguments(&self, context: ExecutionContext) -> Arguments;
}
