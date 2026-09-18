// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/Schemas.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelations;

// Kotlin line 9
pub trait Schemas {
    fn viaduct_schema(&self) -> EngineSchema;
    fn schema(&self) -> GraphQLSchema;
    fn rels(&self) -> GraphQLTypeRelations;
    fn directives_by_location(&self) -> HashMap<DirectiveLocation, HashSet<GraphQLDirective>>;
}

pub struct Schemas_Companion {

}

impl Schemas_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, viaduct_schema: EngineSchema) -> Schemas { Impl::new(viaduct_schema) }

    pub fn invoke(&self, schema: GraphQLSchema) -> Schemas { this(EngineSchema::new(schema)) }
}

pub struct Schemas_Companion_Impl {
    pub viaduct_schema: EngineSchema,
    pub schema: GraphQLSchema,
    pub rels: GraphQLTypeRelations,
    pub directives_by_location: HashMap<DirectiveLocation, HashSet<GraphQLDirective>>,
}

impl Schemas_Companion_Impl {
    pub fn new(viaduct_schema: EngineSchema) -> Self {
        Self { viaduct_schema, schema: viaduct_schema.schema, rels: GraphQLTypeRelations::new(self.schema), directives_by_location: self.schema.directives.todo!("translate CallExpression at Kotlin line 25").group_by(todo!("translate LambdaExpression at Kotlin line 27"), todo!("translate LambdaExpression at Kotlin line 27")).todo!("translate CallExpression at Kotlin line 28") }
    }
}
