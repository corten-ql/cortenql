// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/RootObjectFieldImpl.kt
use std::collections::{HashMap, HashSet};
use crate::root_object_field::RootObjectField;
use crate::type_::Type;
use crate::arguments::Arguments;
use crate::grt::GRT;
use crate::object::Object;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 13
pub struct RootObjectFieldImpl<Parent, UnwrappedType, A> {
    pub name: String,
    pub containing_type: Type<Parent>,
    pub type_: Type<UnwrappedType>,
    pub path_from_query_root: Vec<String>,
}

impl<Parent, UnwrappedType, A> RootObjectFieldImpl<Parent, UnwrappedType, A> {
    pub fn new(name: String, containing_type: Type<Parent>, type_: Type<UnwrappedType>, path_from_query_root: Vec<String>) -> Self {
        Self { name, containing_type, type_, path_from_query_root }
    }
}
