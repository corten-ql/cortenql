// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/validation/GraphQLBuiltIns.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::scalars::Scalars;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 6
pub struct GraphQLBuiltIns {
    pub scalars: HashSet<String>,
    pub viaduct_scalars: HashSet<String>,
    pub directives: HashSet<String>,
    pub viaduct_directives: HashSet<String>,
}

impl GraphQLBuiltIns {
    pub fn new() -> Self {
        Self { scalars: DefaultSchemaFactory::graphql_scalar_names, viaduct_scalars: DefaultSchemaFactory::default_scalars()::todo!("translate CallExpression at Kotlin line 24")::to_set(), directives: set_of("defer".to_owned(), "deprecated".to_owned(), "include".to_owned(), "oneOf".to_owned(), "skip".to_owned(), "specifiedBy".to_owned()), viaduct_directives: set_of("resolver".to_owned(), "backingData".to_owned(), "scope".to_owned(), "idOf".to_owned(), "connection".to_owned(), "edge".to_owned(), "namespaceType".to_owned()) }
    }
}
