// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/SearchHit.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 7
pub trait SearchHit {

}

pub struct SearchHit_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl SearchHit_Reflection {
    pub fn new() -> Self {
        Self { name: "SearchHit".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 12") }
    }
}

pub struct SearchHit_Fields {
    pub typename: Field<SearchHit>,
}

impl SearchHit_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.search_hit.reflection) }
    }
}
