// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/ViaductDataFetchingEnvironmentTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::viaduct_data_fetching_environment::engine_execution_context;
use crate::viaduct_data_fetching_environment::require_viaduct_data_fetching_environment;

// Kotlin line 21
pub struct ViaductDataFetchingEnvironmentTest {

}

impl ViaductDataFetchingEnvironmentTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn default_field_selection_combines_all_merged_fields_with_active_field_scope(&self) {
        let document = Parser::new()::parse_document(todo!("translate StringTemplateExpression at Kotlin line 25").trim_indent());
        let fields = document.definitions.filter_is_instance().single().selection_set.selections.filter_is_instance();
        let fragment = document.definitions.filter_is_instance().single();
        let active_fragments = map_of(todo!("translate BinaryExpression at Kotlin line 33"));
        let bindings = map_of(todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 34"));
        let active_scope = todo!("translate CallExpression at Kotlin line 35");
        let context = todo!("translate CallExpression at Kotlin line 39");
        let graphql_environment = DataFetchingEnvironmentImpl::new_data_fetching_environment()::merged_field(MergedField::new_merged_field(fields)::build())::fragments_by_name(HashMap::new())::variables(map_of(todo!("translate BinaryExpression at Kotlin line 45")))::build();
        let environment: DataFetchingEnvironment = todo!("translate ObjectLiteralExpression at Kotlin line 47");
        let selection = environment.require_viaduct_data_fetching_environment().field_selection;
        assert_same(context, environment.engine_execution_context);
        assert_eq!(fields, selection.selections);
        assert_eq!(active_fragments, selection.fragments);
        assert_eq!(bindings, selection.variables);
    }

    pub fn plain_graph_ql_environment_has_no_viaduct_execution_context(&self) {
        let environment = DataFetchingEnvironmentImpl::new_data_fetching_environment()::build();
        let exception = todo!("translate CallExpression at Kotlin line 65");
        assert!(exception.message.or_empty().starts_with("Expected ViaductDataFetchingEnvironment".to_owned()));
    }
}
