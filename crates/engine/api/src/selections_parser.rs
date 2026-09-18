// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/select/SelectionsParser.kt
use std::collections::{HashMap, HashSet};
use crate::fragment::Fragment;
use crate::cached_document_parser::CachedDocumentParser;
use crate::viaduct_data_fetching_environment::engine_execution_context;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;

// Kotlin line 12
pub struct SelectionsParser {

}

impl SelectionsParser {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse(&self, fragment: Fragment) -> ParsedSelections { ParsedSelections::new(fragment.definition.type_condition.name, fragment.definition.selection_set, fragment.parsed_document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 28").java).todo!("translate CallExpression at Kotlin line 28")) }

    pub fn parse(&self, type_name: String, selections: String) -> ParsedSelections {
        let document = todo!("translate TryExpression at Kotlin line 39");
        return ParsedSelections::from_document(type_name, document);
    }

    pub fn from_data_fetching_environment(&self, type_name: String, env: DataFetchingEnvironment) -> ParsedSelections {
        let selections = env.merged_field.fields.todo!("translate CallExpression at Kotlin line 59").todo!("translate CallExpression at Kotlin line 60").let_(todo!("translate CallableReferenceExpression at Kotlin line 61"));
        return ParsedSelections::new(type_name, selections, env.engine_execution_context.field_scope.fragments);
    }
}
