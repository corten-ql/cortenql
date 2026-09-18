// Draft only. Source core/tenant/codegen/src/test/resources/golden/expected/grts/Auditable.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait Auditable {
    fn get_audit_trail_or_throw(&self, alias: Option<String>) -> Option<List<String>>;
    fn get_audit_trail_or_throw(&self) -> Option<List<String>>;
    fn get_audit_trail(&self, alias: Option<String>) -> Option<List<String>>;
    fn get_audit_trail(&self) -> Option<List<String>>;
}

pub struct Auditable_Reflection {
    pub name: String,
    pub kcls: Inferred,
}

impl Auditable_Reflection {
    pub fn new() -> Self {
        Self { name: "Auditable".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 15") }
    }
}

pub struct Auditable_Fields {
    pub typename: Field<Auditable>,
    pub id: Field<Auditable>,
    pub created_at: Field<Auditable>,
    pub updated_at: Field<Auditable>,
    pub audit_trail: Field<Auditable>,
}

impl Auditable_Fields {
    pub fn new() -> Self {
        Self { typename: viaduct.api.internal.FieldImpl::new("__typename".to_owned(), viaduct.api.grts.auditable.reflection), id: viaduct.api.internal.FieldImpl::new("id".to_owned(), viaduct.api.grts.auditable.reflection), created_at: viaduct.api.internal.FieldImpl::new("createdAt".to_owned(), viaduct.api.grts.auditable.reflection), updated_at: viaduct.api.internal.FieldImpl::new("updatedAt".to_owned(), viaduct.api.grts.auditable.reflection), audit_trail: viaduct.api.internal.FieldImpl::new("auditTrail".to_owned(), viaduct.api.grts.auditable.reflection) }
    }
}
