// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLSchemasTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::coordinate::gj;

// Kotlin line 58
pub struct GraphQLSchemasTest {
    test_directive: Inferred,
}

impl GraphQLSchemasTest {
    pub fn new() -> Self {
        Self { test_directive: GraphQLDirective::new_directive()::name("testDirective".to_owned())::repeatable(false)::valid_locations(Introspection::directive_location::values())::build() }
    }

    pub fn arb_graph_ql_schema_can_generate_an_empty_ish_schema(&self) { todo!("translate CallExpression at Kotlin line 69") }

    pub fn arb_graph_ql_schema_can_generate_a_schema_from_an_empty_graph_ql_types(&self) { todo!("translate CallExpression at Kotlin line 78") }

    pub fn arb_graph_ql_schema_can_generate_a_schema_from_arbitrary_graph_ql_types(&self) { todo!("translate CallExpression at Kotlin line 86") }

    pub fn schema_document_can_be_roundtripped_through_sdl(&self) { todo!("translate CallExpression at Kotlin line 97") }

    pub fn adds_default_values(&self) { todo!("translate CallExpression at Kotlin line 107") }

    pub fn adds_default_values_schema_uncoerced_value_weight(&self) { todo!("translate CallExpression at Kotlin line 130") }

    pub fn adds_applied_directives(&self) { todo!("translate CallExpression at Kotlin line 192") }

    pub fn adds_applied_directives_but_not_on_introspection_elements(&self) { todo!("translate CallExpression at Kotlin line 228") }

    pub fn regression_applied_directives_can_be_binary_encoded_without_directive_cycles(&self) { todo!("translate CallExpression at Kotlin line 255") }

    pub fn add_applied_directives_prevents_direct_cycles_between_directive_arguments(&self) {
        let transformed = control_schema(vec![control_directive("a".to_owned(), GraphQLNonNull::non_null(Scalars::graph_ql_int), Introspection::directive_location::argument_definition), control_directive("b".to_owned(), GraphQLNonNull::non_null(Scalars::graph_ql_int), Introspection::directive_location::argument_definition)]).transform_applied_directives();
        let a_arg_directives = transformed.directive_argument_applied_directive_names("a".to_owned(), "arg".to_owned());
        let b_arg_directives = transformed.directive_argument_applied_directive_names("b".to_owned(), "arg".to_owned());
        assert_eq!(true, todo!("translate BinaryExpression at Kotlin line 297"));
        assert_binary_encodes(transformed);
    }

    pub fn add_applied_directives_prevents_cycles_through_directive_argument_input_fields(&self) {
        let transformed = control_schema(vec![control_directive("a".to_owned(), GraphQLTypeReference::type_ref("InputA".to_owned()), Introspection::directive_location::argument_definition), control_directive("b".to_owned(), GraphQLNonNull::non_null(Scalars::graph_ql_int), Introspection::directive_location::input_field_definition)], vec![GraphQLInputObjectType::new_input_object()::name("InputA".to_owned())::field(GraphQLInputObjectField::new_input_object_field()::name("field".to_owned())::type_(GraphQLNonNull::non_null(Scalars::graph_ql_int)))::build()]).transform_applied_directives();
        let field_has_b = transformed.input_field_applied_directive_names("InputA".to_owned(), "field".to_owned()).contains("b".to_owned());
        let b_arg_has_a = transformed.directive_argument_applied_directive_names("b".to_owned(), "arg".to_owned()).contains("a".to_owned());
        assert_eq!(true, todo!("translate BinaryExpression at Kotlin line 324"));
        assert_binary_encodes(transformed);
    }

    pub fn add_applied_directives_prevents_cycles_through_directive_argument_enum_values(&self) {
        let transformed = control_schema(vec![control_directive("a".to_owned(), GraphQLTypeReference::type_ref("E".to_owned()), Introspection::directive_location::argument_definition), control_directive("b".to_owned(), GraphQLNonNull::non_null(Scalars::graph_ql_int), Introspection::directive_location::enum_value)], vec![GraphQLEnumType::new_enum()::name("E".to_owned())::value("X".to_owned())::build()]).transform_applied_directives();
        let value_has_b = transformed.enum_value_applied_directive_names("E".to_owned(), "X".to_owned()).contains("b".to_owned());
        let b_arg_has_a = transformed.directive_argument_applied_directive_names("b".to_owned(), "arg".to_owned()).contains("a".to_owned());
        assert_eq!(true, todo!("translate BinaryExpression at Kotlin line 347"));
        assert_binary_encodes(transformed);
    }

    pub fn generates_inhabited_one_of_types(&self) { todo!("translate CallExpression at Kotlin line 353") }

    pub fn generated_schemas_do_not_have_cyclic_default_values(&self) { todo!("translate CallExpression at Kotlin line 406") }

    pub fn generated_schemas_do_not_contain_hard_input_cycles(&self) { todo!("translate CallExpression at Kotlin line 472") }

    pub fn generated_schemas_can_contain_values_on_cyclic_input_objects(&self) { todo!("translate CallExpression at Kotlin line 491") }

    pub fn seed_march(&self) { todo!("translate CallExpression at Kotlin line 528") }

    pub fn dump_1_schema(&self) { todo!("translate CallExpression at Kotlin line 549") }

    fn transform_applied_directives(&self, seed: i64, cfg: Config) -> GraphQLSchema {
        let vschema = EngineSchema::new(self);
        let rs = RandomSource::seeded(seed);
        return SchemaTransformer::transform_schema(self, AddAppliedDirectives::new(vschema, IRGen::new(vschema, 0.0, cfg, rs), cfg, rs));
    }

    fn directive_argument_applied_directive_names(&self, directive_name: String, arg_name: String) -> HashSet<String> { get_directive(directive_name).get_argument(arg_name).applied_directives.todo!("translate CallExpression at Kotlin line 644") }

    fn input_field_applied_directive_names(&self, input_name: String, field_name: String) -> HashSet<String> { get_type_as(input_name).get_field(field_name).applied_directives.todo!("translate CallExpression at Kotlin line 653") }

    fn enum_value_applied_directive_names(&self, enum_name: String, value_name: String) -> HashSet<String> { get_type_as(enum_name).get_value(value_name).applied_directives.todo!("translate CallExpression at Kotlin line 662") }

    fn assert_binary_encodes(&self, schema: GraphQLSchema) {
        ByteArrayOutputStream::new()::todo!("translate CallExpression at Kotlin line 665");
    }

    fn control_schema(&self, directives: Vec<GraphQLDirective>, inputs: Vec<GraphQLInputObjectType>, enums: Vec<GraphQLEnumType>) -> GraphQLSchema {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 679")) + (todo!("translate BinaryExpression at Kotlin line 680"));
        let query = GraphQLObjectType::new_object()::name("Query".to_owned())::field(GraphQLFieldDefinition::new_field_definition()::name("placeholder".to_owned())::type_(Scalars::graph_ql_int)::argument(GraphQLArgument::new_argument()::name("arg".to_owned())::type_(Scalars::graph_ql_int)))::build();
        let types = GraphQLTypes::empty::copy(directives.todo!("translate CallExpression at Kotlin line 698"), map_of(todo!("translate BinaryExpression at Kotlin line 699")), inputs.todo!("translate CallExpression at Kotlin line 700"), enums.todo!("translate CallExpression at Kotlin line 701"));
        return SchemaGenerator::new(cfg, RandomSource::seeded(0))::create_schema(types);
    }

    fn control_directive(&self, name: String, arg_type: GraphQLInputType, locations: DirectiveLocation) -> GraphQLDirective { GraphQLDirective::new_directive()::name(name)::argument(GraphQLArgument::new_argument()::name("arg".to_owned())::type_(arg_type))::valid_locations(locations)::build() }
}

pub struct GraphQLSchemasTest_CollectAppliedDirectives {
    pub directives: Inferred,
}

impl GraphQLSchemasTest_CollectAppliedDirectives {
    pub fn new() -> Self {
        Self { directives: vec![] }
    }

    pub fn visit_graph_ql_applied_directive(&self, node: GraphQLAppliedDirective, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        self.directives += node;
        return TraversalControl::continue_;
    }
}

pub struct GraphQLSchemasTest_CollectDefaultables {
    pub include_one_of_fields: bool,
    pub defaultables: Inferred,
}

impl GraphQLSchemasTest_CollectDefaultables {
    pub fn new(include_one_of_fields: bool) -> Self {
        Self { include_one_of_fields, defaultables: vec![] }
    }

    pub fn visit_graph_ql_argument(&self, node: GraphQLArgument, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        self.defaultables += node.argument_default_value;
        return TraversalControl::continue_;
    }

    pub fn visit_graph_ql_input_object_field(&self, node: GraphQLInputObjectField, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        let parent = context.parent_node;
        if todo!("translate IsExpression at Kotlin line 586") && parent.is_one_of && !self.include_one_of_fields {
            return TraversalControl::continue_;
        };
        self.defaultables += node.input_field_default_value;
        return TraversalControl::continue_;
    }

    pub fn visit_graph_ql_directive(&self, node: GraphQLDirective, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl {
        if todo!("translate BinaryExpression at Kotlin line 598") {
            return TraversalControl::abort;
        };
        return TraversalControl::continue_;
    }

    pub fn visit_graph_ql_type(&self, node: GraphQLSchemaElement, context: TraverserContext<GraphQLSchemaElement>) -> TraversalControl { if todo!("translate IsExpression at Kotlin line 609") && node.name.starts_with("__".to_owned()) {
        TraversalControl::abort;
    } else {
        TraversalControl::continue_;
    } }
}
