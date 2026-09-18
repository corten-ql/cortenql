// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsAreSchematicallyValid.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use crate::validator::Validator;

// Kotlin line 20
pub struct RequiredSelectionsAreSchematicallyValid {
    schema: EngineSchema,
    validator: Inferred,
}

impl RequiredSelectionsAreSchematicallyValid {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema, validator: DocumentValidator::new() }
    }

    pub fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        let required_selections = if ctx.field_name != None {
            ctx.required_selection_set_registry.get_required_selection_sets_for_field(ctx.type_name, ctx.field_name);
        } else {
            ctx.required_selection_set_registry.get_required_selection_sets_for_type(ctx.type_name);
        };
        required_selections.todo!("translate CallExpression at Kotlin line 30");
    }

    fn validate(&self, type_name: String, field_name: Option<String>, rss: RequiredSelectionSet) {
        let errs = self.validator.validate_document(self.schema.schema, rss.selections.to_document(), Locale::get_default());
        if errs.is_not_empty() {
            todo!("map exception to Result at Kotlin line 40");
        };
    }
}

// Kotlin line 45
pub struct DocumentValidator {
    validator: Inferred,
}

impl DocumentValidator {
    pub fn new() -> Self {
        Self { validator: GJValidator::new() }
    }

    pub fn validate_document(&self, schema: GraphQLSchema, document: Document, locale: Locale) -> Vec<ValidationError> {
        let graphql_java_errors = self.validator.validate_document(schema, document, todo!("translate LambdaExpression at Kotlin line 57"), locale, QueryComplexityLimits::none);
        return graphql_java_errors + validate_no_unused_fragments(document);
    }
}

// Kotlin line 66
fn validate_no_unused_fragments(document: Document) -> Vec<ValidationError> {
    let fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 72").java);
    if fragments.len() == 1 {
        return vec![];
    };
    let fragment_spreads = HashSet::new();
    if fragments.todo!("translate CallExpression at Kotlin line 78") {
        fragment_spreads += EntryPointFragmentName;
    };
    fragments.todo!("translate CallExpression at Kotlin line 82");
    return fragments.todo!("translate CallExpression at Kotlin line 86");
}

// Kotlin line 103
fn collect_fragment_spreads(selection_set: Option<SelectionSet>, fragment_spreads: HashSet<String>) {
    todo!("translate SafeQualifiedExpression at Kotlin line 107");
}

// Kotlin line 117
pub struct RequiredSelectionsAreInvalid {
    pub type_name: String,
    pub field_name: Option<String>,
    pub rss: RequiredSelectionSet,
    pub errors: Vec<ValidationError>,
    pub message: String,
}

impl RequiredSelectionsAreInvalid {
    pub fn new(type_name: String, field_name: Option<String>, rss: RequiredSelectionSet, errors: Vec<ValidationError>) -> Self {
        Self { type_name, field_name, rss, errors, message: todo!("derive property at Kotlin line 123") }
    }
}
