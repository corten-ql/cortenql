// Draft only. Source core/tenant/codegen/src/main/kotlin/viaduct/tenant/codegen/cli/ForbiddenSelectionDirectiveChecker.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::viaduct_query_traverser::ViaductQueryTraverser;

// Kotlin line 12
pub struct ForbiddenSelectionDirectiveChecker {
    schema: GraphQLSchema,
    directive_names: HashSet<String>,
    pub is_enabled: bool,
}

impl ForbiddenSelectionDirectiveChecker {
    pub fn new(schema: GraphQLSchema, directive_names: HashSet<String>) -> Self {
        Self { schema, directive_names, is_enabled: todo!("derive property at Kotlin line 29") }
    }

    pub fn violations(&self, root: Node<KotlinAny>, root_parent_type: GraphQLCompositeType, fragments_by_name: HashMap<String, FragmentDefinition>) -> HashSet<Violation> {
        if !self.is_enabled { return HashSet::new() };
        let violations = linked_set_of();
        ViaductQueryTraverser::new_query_traverser()::schema(self.schema)::root(root)::root_parent_type(root_parent_type)::fragments_by_name(fragments_by_name)::options(QueryTraversalOptions::default_options()::coerce_field_arguments(false))::build()::visit_pre_order(todo!("translate ObjectLiteralExpression at Kotlin line 51"));
        return violations;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForbiddenSelectionDirectiveChecker_Violation {
    pub field_coordinate: String,
    pub directive_name: String,
}

impl ForbiddenSelectionDirectiveChecker_Violation {
    pub fn new(field_coordinate: String, directive_name: String) -> Self {
        Self { field_coordinate, directive_name }
    }

    pub fn message(&self) -> String { format!("selects {}, which carries @{}. Fields with this directive must not be selected.", self.field_coordinate, self.directive_name) }
}
