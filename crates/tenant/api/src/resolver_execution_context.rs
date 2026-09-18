// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/context/ResolverExecutionContext.kt
use std::collections::{HashMap, HashSet};
use crate::query_from_annotation::QueryFromAnnotation;
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::node_object::NodeObject;
use crate::object::Object;
use crate::query::Query;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::stable_api::StableApi;

// Kotlin line 12
pub trait ResolverExecutionContext<Q> {
    async fn query(&self, operation: QueryFromAnnotation, variables: HashMap<String, Option<KotlinAny>>) -> Q;
    fn global_id_string_for<T>(&self, type_: Type<T>, internal_id: String) -> String;
    fn ref_<T>(&self, id: GlobalID<T>) -> T;
    fn ref_<T>(&self, call: RootFieldCall<T>) -> T;
}
