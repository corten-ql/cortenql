// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/BaseFieldExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::selection_set::SelectionSet;
use crate::arguments::Arguments;
use crate::composite_output::CompositeOutput;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 10
#[derive(Debug, Clone, PartialEq)]
pub struct Caller {
    pub tenant_name: Option<String>,
    pub type_name: String,
    pub field_name: Option<String>,
    pub coordinate_string: String,
}

impl Caller {
    pub fn new(tenant_name: Option<String>, type_name: String, field_name: Option<String>) -> Self {
        Self { tenant_name, type_name, field_name, coordinate_string: todo!("derive property at Kotlin line 25") }
    }
}

// Kotlin line 29
pub trait BaseFieldExecutionContext<Q, A, R> {
    fn caller(&self) -> Option<Caller> { None }
    fn arguments(&self) -> A;
}

// Kotlin line 55
pub trait SelectiveFieldExecutionContext<R> {
    fn selections(&self) -> SelectionSet<R>;
}

// Kotlin line 64
pub trait ResolverOwnedSelectionsContext<R> {
    fn owned_selections(&self) -> SelectionSet<R>;
}
