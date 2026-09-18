// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/bootstrap/test/grts/Query.kt
use std::collections::{HashMap, HashSet};
use crate::internal_context::InternalContext;
use crate::object_base::ObjectBase;
use crate::type_::Type;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;

// Kotlin line 9
pub struct Query {
    pub context: InternalContext,
    pub engine_object_data: EngineObjectData,
}

impl Query {
    pub fn new(context: InternalContext, engine_object_data: EngineObjectData) -> Self {
        Self { context, engine_object_data }
    }
}

pub struct Query_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Query_Reflection {
    pub fn new() -> Self {
        Self { name: "Query".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 13") }
    }
}
