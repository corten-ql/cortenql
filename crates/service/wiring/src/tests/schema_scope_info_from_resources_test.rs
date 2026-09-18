// Draft only. Source core/service/wiring/src/test/kotlin/viaduct/service/SchemaScopeInfoFromResourcesTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_scoping::schema_scoping::SchemaScoping;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;

// Kotlin line 10
pub struct SchemaScopeInfoFromResourcesTest {
    declared: Inferred,
}

impl SchemaScopeInfoFromResourcesTest {
    pub fn new() -> Self {
        Self { declared: SchemaScopeInfo::declared_in(SchemaScoping::new(set_of("default".to_owned(), "extras".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 20"), todo!("translate BinaryExpression at Kotlin line 21")))) }
    }

    pub fn the_declared_scoped_schemas_come_back_id_for_id_ordered(&self) {
        assert_eq!(vec![SchemaScopeInfo::Scoped::new("publicSchema".to_owned(), set_of("default".to_owned())), SchemaScopeInfo::Scoped::new("publicSchemaWithExtras".to_owned(), set_of("default".to_owned(), "extras".to_owned()))], self.declared);
    }

    pub fn a_declared_selection_resolves_to_exactly_those_views(&self) {
        assert_eq!(vec![SchemaScopeInfo::Scoped::new("publicSchema".to_owned(), set_of("default".to_owned()))], SchemaScopeInfo::select(self.declared, set_of("publicSchema".to_owned())));
    }

    pub fn an_undeclared_selection_is_rejected_and_names_every_unknown_id(&self) {
        let message = todo!("translate PostfixExpression at Kotlin line 47");
        assert!(message.contains("[alsoNope, nope]".to_owned()), message);
        assert!(message.contains("publicSchema".to_owned()), message);
    }

    pub fn a_selection_mixing_declared_and_undeclared_ids_is_rejected_rather_than_partially_resolved(&self) {
        let message = todo!("translate PostfixExpression at Kotlin line 57");
        assert!(message.contains("[renamed]".to_owned()), message);
    }

    pub fn selecting_nothing_selects_nothing(&self) {
        assert_eq!(vec![], SchemaScopeInfo::select(self.declared, HashSet::new()));
    }

    pub fn an_application_that_declares_no_scopes_is_told_where_to_declare_them(&self) {
        let message = todo!("translate PostfixExpression at Kotlin line 72");
        assert!(message.contains(SchemaScopingManifest::resource_path), message);
        assert!(message.contains("scopes.yaml".to_owned()), message);
        assert!(message.contains("withScopedSchemas".to_owned()), message);
    }
}
