// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/EngineSchema.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelations;

// Kotlin line 9
pub struct EngineSchema {
    pub schema: GraphQLSchema,
    pub rels: GraphQLTypeRelations,
    mutation_namespace_types: HashSet<String>,
}

impl EngineSchema {
    pub fn new(schema: GraphQLSchema, rels: GraphQLTypeRelations) -> Self {
        Self { schema, rels, mutation_namespace_types: todo!("derive property at Kotlin line 33") }
    }

    pub fn copy(&self, schema: GraphQLSchema) -> EngineSchema { EngineSchema::new(schema) }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate BinaryExpression at Kotlin line 27") || (other != None && java_class == other.java_class && self.schema == (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 27")).schema) }

    pub fn hash_code(&self) -> i32 { self.schema.hash_code() }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 31") }

    pub fn is_mutation_namespace_type(&self, type_name: String) -> bool { todo!("translate BinaryExpression at Kotlin line 37") }

    fn collect_namespace_types_from(&self, root: Option<GraphQLObjectType>) -> HashSet<String> {
        if root == None { return HashSet::new() };
        let namespace_types = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 44");
        walk(root);
        return namespace_types;
    }
}

// Kotlin line 62
pub struct FullSchema {

}

impl FullSchema {
    pub fn new() -> Self {
        Self {  }
    }
}
