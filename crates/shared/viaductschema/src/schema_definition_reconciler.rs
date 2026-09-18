// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/SchemaDefinitionReconciler.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use crate::schema_provenance::SchemaProvenance;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;

// Kotlin line 34
pub struct SchemaDefinitionException {
    pub message: String,
    pub locations: Vec<SourceLocation>,
    pub cause: Option<KotlinError>,
}

impl SchemaDefinitionException {
    pub fn new(message: String, locations: Vec<SourceLocation>, cause: Option<KotlinError>) -> Self {
        Self { message, locations, cause }
    }
}

// Kotlin line 41
pub struct SchemaDefinitionReconciler {

}

impl SchemaDefinitionReconciler {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse(&self, reader: Reader) -> TypeDefinitionRegistry { todo!("translate CallExpression at Kotlin line 42") }

    pub fn parse_sources(&self, sources: Vec<(String, String)>) -> TypeDefinitionRegistry { todo!("translate CallExpression at Kotlin line 44") }

    pub fn parse_sources_with_locations(&self, sources: Vec<(String, String)>) -> TypeDefinitionRegistry { reconcile(sources.todo!("translate CallExpression at Kotlin line 49").to_list()) }

    fn without_error_locations(&self, parse: Box<dyn Fn() -> TypeDefinitionRegistry>) -> TypeDefinitionRegistry { todo!("translate TryExpression at Kotlin line 60") }

    fn read_definitions(&self, reader: Reader) -> Vec<Definition<KotlinAny>> { todo!("translate TryExpression at Kotlin line 67") }

    fn reconcile(&self, definitions: Vec<Definition<KotlinAny>>) -> TypeDefinitionRegistry {
        let accepted = vec![];
        let by_identity = HashMap::new();
        let claim_order = todo!("translate CallExpression at Kotlin line 88").todo!("translate CallExpression at Kotlin line 89").todo!("translate CallExpression at Kotlin line 90").todo!("translate CallExpression at Kotlin line 91");
        definitions.with_index().todo!("translate CallExpression at Kotlin line 92").todo!("translate CallExpression at Kotlin line 92");
        let reconciled = accepted.todo!("translate CallExpression at Kotlin line 113").todo!("translate CallExpression at Kotlin line 113");
        validate_members(reconciled);
        return SchemaParser::new()::build_registry(Document::new_document()::definitions(reconciled)::build());
    }

    fn validate_members(&self, definitions: Vec<Definition<KotlinAny>>) {
        let members = HashMap::new();
        definitions.todo!("translate CallExpression at Kotlin line 120");
    }

    fn provenance(&self, definition: Option<Definition<KotlinAny>>) -> Inferred { SchemaProvenance::parse(todo!("translate SafeQualifiedExpression at Kotlin line 148")) }

    fn identity(&self, definition: Definition<KotlinAny>) -> String { todo!("translate WhenExpression at Kotlin line 151") }

    pub fn semantically_equal(&self, left: Node<KotlinAny>, right: Node<KotlinAny>) -> bool {
        if left.java_class != right.java_class || !left.is_equal_to(right) { return false };
        if todo!("translate IsExpression at Kotlin line 164") && todo!("translate IsExpression at Kotlin line 164") && left.is_repeatable != right.is_repeatable { return false };
        if todo!("translate IsExpression at Kotlin line 165") && todo!("translate IsExpression at Kotlin line 165") {
            if todo!("translate SafeQualifiedExpression at Kotlin line 166") != todo!("translate SafeQualifiedExpression at Kotlin line 166") { return false };
        };
        let left_children = left.named_children.children;
        let right_children = right.named_children.children;
        if left_children.keys != right_children.keys { return false };
        return left_children.todo!("translate CallExpression at Kotlin line 172");
    }
}
