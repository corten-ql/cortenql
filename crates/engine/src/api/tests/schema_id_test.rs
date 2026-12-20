use cortenql_errors::throwable::IllegalArgumentException;

use crate::api::schema_id::SchemaId;

#[test]
fn scoped_schema_keeps_its_name_and_scopes() {
    let schema_id = SchemaId::scoped("host", ["pricing", "listings"]).unwrap();
    assert_eq!("host", schema_id.id());
    let SchemaId::Scoped(scoped) = &schema_id else { panic!("not scoped") };
    assert!(scoped.scope_ids().iter().eq(["listings", "pricing"]));
    assert_eq!(schema_id, SchemaId::scoped("host", ["listings", "pricing"]).unwrap());
    assert_eq!("Scoped(id=host, scopeIds=[listings, pricing])", schema_id.to_string());
}

#[test]
fn scoped_schema_requires_at_least_one_scope() {
    let error = SchemaId::scoped("host", Vec::<String>::new()).unwrap_err();
    assert!(error.is::<IllegalArgumentException>());
}

#[test]
fn fixed_schemas_have_their_upstream_ids() {
    assert_eq!("SchemaId(id='BASE')", SchemaId::default().to_string());
    assert_eq!("NONE", SchemaId::None.id());
    assert_ne!(SchemaId::Base, SchemaId::Internal("BASE"));
}
