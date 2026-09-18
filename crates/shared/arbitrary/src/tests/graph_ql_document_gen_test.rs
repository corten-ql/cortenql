// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLDocumentGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::arb_ext::as_sequence;
use crate::checked_arb::with_check;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::graph_ql_type_relations::GraphQLTypeRelations;
use vd_shared_graphql::graph_ql_oss_extensions::all_children;
use vd_shared_graphql::graph_ql_oss_extensions::all_children_of_type;

// Kotlin line 47
pub struct GraphQLDocumentGenTest {
    schema: String,
}

impl GraphQLDocumentGenTest {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 51").trim_indent().as_schema }
    }

    fn mk_config(&self, alias_weight: f64, anonymous_operation_weight: f64, ban_directive_names: HashSet<String>, ban_selection_coordinates: HashSet<TypeOrFieldCoordinate>, document_uncoerced_value_weight: f64, directive_weight: CompoundingWeight, explicit_null_value_weight: f64, field_name_length: i32, field_selection_weight: CompoundingWeight, fragment_definition_weight: f64, fragment_spread_weight: CompoundingWeight, implicit_null_value_weight: f64, inline_fragment_weight: CompoundingWeight, max_selection_set_depth: i32, operation_count: i32, type_name_length: i32, untyped_inline_fragment_weight: f64, variable_weight: f64) -> Config { Config::default + (todo!("translate BinaryExpression at Kotlin line 85")) + (todo!("translate BinaryExpression at Kotlin line 86")) + (todo!("translate BinaryExpression at Kotlin line 87")) + (todo!("translate BinaryExpression at Kotlin line 88")) + (todo!("translate BinaryExpression at Kotlin line 89")) + (todo!("translate BinaryExpression at Kotlin line 90")) + (todo!("translate BinaryExpression at Kotlin line 91")) + (todo!("translate BinaryExpression at Kotlin line 92")) + (todo!("translate BinaryExpression at Kotlin line 93")) + (todo!("translate BinaryExpression at Kotlin line 94")) + (todo!("translate BinaryExpression at Kotlin line 95")) + (todo!("translate BinaryExpression at Kotlin line 96")) + (todo!("translate BinaryExpression at Kotlin line 97")) + (todo!("translate BinaryExpression at Kotlin line 98")) + (todo!("translate BinaryExpression at Kotlin line 99")) + (todo!("translate BinaryExpression at Kotlin line 100")) + (todo!("translate BinaryExpression at Kotlin line 101")) + (todo!("translate BinaryExpression at Kotlin line 102")) }

    pub fn manual_inspection(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn arb_graph_ql_document_generates_valid_documents_with_minimal_config_for_trivial_schema(&self) {
        assert_all_documents_valid("type Query { x:Int }".to_owned(), mk_config());
    }

    pub fn arb_graph_ql_document_generates_valid_documents_with_default_config_for_trivial_schema(&self) {
        assert_all_documents_valid("type Query { x:Int }".to_owned(), Config::default);
    }

    pub fn arb_graph_ql_document_generates_valid_documents_with_default_config(&self) {
        assert_all_documents_valid(self.schema, Config::default);
    }

    pub fn arb_graph_ql_document_generates_valid_documents_for_schemas_with_default_values(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 138").trim_indent().as_schema;
        assert_all_documents_valid(schema, Config::default);
    }

    pub fn arb_graph_ql_document_generates_valid_documents_for_arbitrary_schemas(&self) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 152")) + (todo!("translate BinaryExpression at Kotlin line 153")) + (todo!("translate BinaryExpression at Kotlin line 154"));
        let iter = sqrt(iterations.to_double()).to_int();
        Arb::graph_ql_schema(cfg)::take(iter, random_source)::todo!("translate CallExpression at Kotlin line 164");
        Arb::viaduct_schema(cfg)::take(iter, random_source)::todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn arb_graph_ql_document_generates_valid_documents_with_minimal_config(&self) {
        assert_all_documents_valid(self.schema, mk_config());
    }

    pub fn arb_graph_ql_document_merged_field_subselections(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 185").trim_indent());
    }

    pub fn arb_graph_ql_document_merged_field_subselections_with_interfaces(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent());
    }

    pub fn arb_graph_ql_document_union_selections(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent(), Config::default + (todo!("translate BinaryExpression at Kotlin line 212")));
    }

    pub fn arb_graph_ql_document_cyclic_input_objects(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 219").trim_indent());
    }

    pub fn arb_graph_ql_document_cyclic_output_objects(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 229").trim_indent());
    }

    pub fn arb_graph_ql_document_schemas_with_subscriptions(&self) {
        assert_all_documents_valid(todo!("translate StringTemplateExpression at Kotlin line 239").trim_indent());
    }

    pub fn arb_graph_ql_document_schemas_with_subscriptions_and_incremental_directives(&self) { todo!("translate CallExpression at Kotlin line 249") }

    pub fn arb_graph_ql_document_schemas_with_mutations_and_incremental_directives(&self) { todo!("translate CallExpression at Kotlin line 273") }

    pub fn alias_weight(&self) {
        todo!("translate CallExpression at Kotlin line 299");
    }

    pub fn anonymous_operation_weight(&self) {
        todo!("translate CallExpression at Kotlin line 318");
    }

    pub fn ban_selection_coordinates(&self) { todo!("translate CallExpression at Kotlin line 339") }

    pub fn directive_weight(&self) { todo!("translate CallExpression at Kotlin line 364") }

    pub fn document_uncoerced_value_weight(&self) { todo!("translate CallExpression at Kotlin line 382") }

    pub fn ban_directive_names(&self) { todo!("translate CallExpression at Kotlin line 402") }

    pub fn field_name_length_alias_names(&self) { todo!("translate CallExpression at Kotlin line 413") }

    pub fn fragment_definition_weight(&self) { todo!("translate CallExpression at Kotlin line 433") }

    pub fn fragment_spread_weight(&self) { todo!("translate CallExpression at Kotlin line 451") }

    pub fn implicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 469") }

    pub fn inline_fragment_weight(&self) { todo!("translate CallExpression at Kotlin line 500") }

    pub fn operation_count(&self) { todo!("translate CallExpression at Kotlin line 521") }

    pub fn untyped_inline_fragment_weight(&self) { todo!("translate CallExpression at Kotlin line 534") }

    pub fn variable_weight(&self) { todo!("translate CallExpression at Kotlin line 558") }

    pub fn variable_weight_variable_reuse_stress_test(&self) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 590")) + (todo!("translate BinaryExpression at Kotlin line 591")) + (todo!("translate BinaryExpression at Kotlin line 592"));
        assert_all_documents_valid("type Query { x(a:Int!):Int }".to_owned(), cfg);
    }

    pub fn variable_weight_no_variables_in_directives_on_variables(&self) { todo!("translate CallExpression at Kotlin line 598") }

    pub fn variable_weight_nullable_variables_are_not_used_in_non_nullable_positions(&self) { todo!("translate CallExpression at Kotlin line 624") }

    fn assert_all_documents_valid(&self, sdl: String, cfg: Config) -> Inferred { assert_all_documents_valid(sdl.as_schema, cfg) }

    fn assert_all_documents_valid(&self, schema: EngineSchema, cfg: Config, iter: i32) { todo!("translate CallExpression at Kotlin line 649") }

    fn assert_all_documents_valid(&self, schema: GraphQLSchema, cfg: Config, iter: i32) { todo!("translate CallExpression at Kotlin line 658") }

    fn assert_all_valid(&self, schema: GraphQLSchema, iter: i32) { todo!("translate CallExpression at Kotlin line 666") }

    fn min_invalid(&self, schema: GraphQLSchema, iter: i32) -> Option<Document> {
        return todo!("translate SafeQualifiedExpression at Kotlin line 687");
    }
}

// Kotlin line 693
fn validate(schema: GraphQLSchema, doc: Document) -> Vec<ValidationError> { ParseAndValidate::validate(schema, doc) }

// Kotlin line 698
fn debug(schema: GraphQLSchema, doc: Document, extras: KotlinAny) {
    let rels = GraphQLTypeRelations::new(schema);
    let doc_string = AstPrinter::print_ast(doc);
    println!(doc_string);
    let operations = doc.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 709").java);
    let children = doc.children;
    let all_children = doc.all_children;
    let x = 1;
}
