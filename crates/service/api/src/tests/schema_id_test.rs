// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/SchemaIdTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct SchemaIdTest {

}

impl SchemaIdTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn scoped_schema_keeps_its_name_and_scopes(&self) {
        let schema_id = SchemaId::Scoped::new("host".to_owned(), set_of("listings".to_owned(), "pricing".to_owned()));
        assert_eq!("host".to_owned(), schema_id.id);
        assert_eq!(set_of("listings".to_owned(), "pricing".to_owned()), schema_id.scope_ids);
    }

    pub fn scoped_schema_requires_at_least_one_scope(&self) {
        todo!("translate CallExpression at Kotlin line 20");
    }
}
