// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/reflect/RootObjectField.kt
use std::collections::{HashMap, HashSet};
use crate::arguments::Arguments;
use crate::grt::GRT;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub trait RootObjectField<Parent, UnwrappedType, A> {
    fn path_from_query_root(&self) -> Vec<String>;
}
