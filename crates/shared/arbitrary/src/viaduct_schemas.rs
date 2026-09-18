// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ViaductSchemas.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::random_source_ext::sample_weight;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 29
pub fn viaduct_schema(receiver: Companion, cfg: Config) -> Arb<EngineSchema> { todo!("translate CallExpression at Kotlin line 31") }

// Kotlin line 35
pub fn viaduct_schema(receiver: Companion, gj_schema: GraphQLSchema, cfg: Config) -> Arb<EngineSchema> { todo!("translate CallExpression at Kotlin line 40") }

// Kotlin line 44
pub struct ViaductSchemaGen {
    pub cfg: Config,
    pub rs: RandomSource,
}

impl ViaductSchemaGen {
    pub fn new(cfg: Config, rs: RandomSource) -> Self {
        Self { cfg, rs }
    }

    pub fn gen_(&self) -> EngineSchema { gen_(Arb::graph_ql_schema(self.cfg)::next(self.rs)) }

    pub fn gen_(&self, gj_schema: GraphQLSchema) -> EngineSchema {
        let transformed = gj_schema.todo!("translate CallExpression at Kotlin line 48");
        return EngineSchema::new(transformed);
    }
}

// Kotlin line 60
pub struct AddNamespaceTypes {
    directive_name: Inferred,
}

impl AddNamespaceTypes {
    pub fn new() -> Self {
        Self { directive_name: DefaultDirective::namespace_type::directive_name }
    }

    pub fn invoke(&self, gj_schema: GraphQLSchema, cfg: Config, rs: RandomSource) -> GraphQLSchema {
        let operation_roots = set_of_not_null(todo!("translate SafeQualifiedExpression at Kotlin line 69"), todo!("translate SafeQualifiedExpression at Kotlin line 70"), todo!("translate SafeQualifiedExpression at Kotlin line 71"));
        let object_references = ObjectRefs::new(gj_schema);
        let namespace_type_names = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 76");
        walk(gj_schema.query_type);
        walk(gj_schema.mutation_type);
        return add_namespace_types(gj_schema, namespace_type_names);
    }

    fn add_namespace_types(&self, gj_schema: GraphQLSchema, type_names: HashSet<String>) -> GraphQLSchema {
        if type_names.is_empty() { return gj_schema };
        let directive_definition = gj_schema.get_directive(self.directive_name).unwrap_or_else(|| GraphQLDirective::new_directive()::name(self.directive_name)::valid_location(DirectiveLocation::object)::build());
        let applied_directive = directive_definition.to_applied_directive();
        let schema_with_directive = if gj_schema.get_directive(self.directive_name) == None {
            gj_schema.todo!("translate CallExpression at Kotlin line 124");
        } else {
            gj_schema;
        };
        return SchemaTransformer::transform_schema(schema_with_directive, todo!("translate ObjectLiteralExpression at Kotlin line 131"));
    }

    fn can_be_namespace_field(&self, target: GraphQLObjectType, operation_roots: HashSet<String>, object_refs: ObjectRefs) -> bool { arguments.is_empty() && todo!("translate IsExpression at Kotlin line 192") && todo!("translate IsExpression at Kotlin line 193") && todo!("translate BinaryExpression at Kotlin line 194") && object_refs.inbound_field_counts[target.name] == 1 && todo!("translate BinaryExpression at Kotlin line 196") && !has_applied_directive(DefaultDirective::resolver::directive_name) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddNamespaceTypes_ObjectRefs {
    pub inbound_field_counts: HashMap<String, i32>,
    pub appears_in_unions_or_interfaces: HashSet<String>,
}

impl AddNamespaceTypes_ObjectRefs {
    pub fn new(inbound_field_counts: HashMap<String, i32>, appears_in_unions_or_interfaces: HashSet<String>) -> Self {
        Self { inbound_field_counts, appears_in_unions_or_interfaces }
    }
}

pub struct AddNamespaceTypes_ObjectRefs_Companion {

}

impl AddNamespaceTypes_ObjectRefs_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, schema: GraphQLSchema) -> ObjectRefs {
        let inbound_field_counts = HashMap::new();
        let appears_in_unions_or_interfaces = HashSet::new();
        schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 157");
        return ObjectRefs::new(inbound_field_counts, appears_in_unions_or_interfaces);
    }
}
