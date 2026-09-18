// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/select/EngineSelectionSetFactoryImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_engine_api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::tests::select_test_schema_fixture::SelectTestSchemaFixture;

// Kotlin line 25
pub struct EngineSelectionSetFactoryImplTest {
    factory: Inferred,
}

impl EngineSelectionSetFactoryImplTest {
    pub fn new() -> Self {
        Self { factory: EngineSelectionSetFactoryImpl::new(EngineSchema::new(SelectTestSchemaFixture::schema)) }
    }

    pub fn empty(&self) {
        let ss = self.factory.engine_selection_set("Query".to_owned(), "__typename @skip(if:true)".to_owned(), HashMap::new());
        assert!(ss.is_empty());
    }

    pub fn throws_on_empty_selections_string(&self) {
        todo!("translate CallExpression at Kotlin line 42");
    }

    pub fn throws_on_unknown_type(&self) {
        todo!("translate CallExpression at Kotlin line 49");
    }

    pub fn throws_on_unparseasble_selections(&self) {
        todo!("translate CallExpression at Kotlin line 56");
    }

    pub fn create_from_string(&self) {
        let ss = self.factory.engine_selection_set("Foo".to_owned(), "id fooSelf { fooId }".to_owned(), HashMap::new());
        assert_eq!("Foo".to_owned(), ss.type_);
        assert!(ss.contains_field("Foo".to_owned(), "id".to_owned()));
        assert!(ss.contains_field("Foo".to_owned(), "fooSelf".to_owned()));
        assert_false(ss.contains_field("Foo".to_owned(), "__typename".to_owned()));
        assert!(ss.selection_set_for_field("Foo".to_owned(), "fooSelf".to_owned()).contains_field("Foo".to_owned(), "fooId".to_owned()));
    }

    pub fn create_from_data_fetching_environment(&self) {
        todo!("translate ForExpression at Kotlin line 77");
    }

    pub fn create_from_data_fetching_environment_produces_key_compatible_selections(&self) {
        let field_execution_scope = mockk();
        todo!("translate CallExpression at Kotlin line 126").returns(HashMap::new());
        todo!("translate CallExpression at Kotlin line 127").returns(HashMap::new());
        let engine_execution_context = mockk();
        todo!("translate CallExpression at Kotlin line 129").returns(field_execution_scope);
        let env = mockk();
        let env_field = Field::new("field".to_owned(), SelectionSet::new(vec![Field::new("id".to_owned()), Field::new("fooSelf".to_owned(), SelectionSet::new(vec![Field::new("fooId".to_owned())]))]));
        todo!("translate CallExpression at Kotlin line 147").returns(MergedField::new_merged_field(env_field)::build());
        todo!("translate CallExpression at Kotlin line 148").returns(engine_execution_context);
        todo!("translate CallExpression at Kotlin line 149").returns(ExecutionStepInfo::new_execution_step_info()::type_(SelectTestSchemaFixture::schema::get_object_type("Foo".to_owned()))::build());
        let from_dfe = require_not_null(self.factory.engine_selection_set(env));
        let from_parsed = self.factory.engine_selection_set("Foo".to_owned(), "id fooSelf { fooId }".to_owned(), HashMap::new());
        assert_eq!(from_parsed.document, from_dfe.document);
        assert_eq!(from_parsed.variables, from_dfe.variables);
    }

    pub fn create_from_data_fetching_environment_not_composite(&self) {
        let env = mockk();
        todo!("translate CallExpression at Kotlin line 165").returns(ExecutionStepInfo::new_execution_step_info()::type_(SelectTestSchemaFixture::schema::get_type_as("ID".to_owned()))::build());
        assert_null(self.factory.engine_selection_set(env));
    }

    pub fn create_from_parsed_selections(&self) {
        let ss = self.factory.engine_selection_set(SelectionsParser::parse("Query".to_owned(), "__typename".to_owned()), HashMap::new());
        assert_eq!("Query".to_owned(), ss.type_);
        assert!(ss.contains_field("Query".to_owned(), "__typename".to_owned()));
    }

    pub fn create_from_parsed_selections_with_variables(&self) {
        let ss = self.factory.engine_selection_set(SelectionsParser::parse("Query".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 188")), map_of(todo!("translate BinaryExpression at Kotlin line 189")));
        assert_eq!("Query".to_owned(), ss.type_);
        assert_false(ss.contains_field("Query".to_owned(), "__typename".to_owned()));
    }

    pub fn create_from_parsed_selections_not_in_schema(&self) {
        let parsed = SelectionsParser::parse("Other".to_owned(), "__typename".to_owned());
        todo!("translate CallExpression at Kotlin line 198");
    }
}
