// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/execution/VariableInlinerTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::document_parser::DocumentParser;
use vd_shared_graphql::scalars::Scalars;
use vd_shared_graphql::value_extensions::raw_value;

// Kotlin line 36
pub struct VariableInlinerTest {

}

impl VariableInlinerTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn inlines_date_time(&self) {
        assert_preserves_scalar(Scalars::date_time_scalar, OffsetDateTime::parse("2025-01-02T03:04:05Z".to_owned()));
    }

    pub fn inlines_long(&self) {
        assert_preserves_scalar(Scalars::graph_ql_long, -1i64);
    }

    pub fn inlining_preserves_int_argument_values(&self) { todo!("translate CallExpression at Kotlin line 52") }

    pub fn inlines_negative_required_int(&self) {
        let inliner = mk_inliner("type Query { f(value: Int!): Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 89")));
        let result = inliner.shallow_inline(parse_field(todo!("translate StringTemplateExpression at Kotlin line 92")));
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 94").java, result.arguments.single().value);
    }

    pub fn inlines_negative_nullable_int(&self) {
        let inliner = mk_inliner("type Query { f(value: Int): Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 101")));
        let result = inliner.shallow_inline(parse_field(todo!("translate StringTemplateExpression at Kotlin line 104")));
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 106").java, result.arguments.single().value);
    }

    pub fn inlines_negative_int_in_list(&self) {
        let inliner = mk_inliner("type Query { f(values: [Int!]!): Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 113")));
        let result = inliner.shallow_inline(parse_field(todo!("translate StringTemplateExpression at Kotlin line 116")));
        let values = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 117").java, result.arguments.single().value);
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 119").java, values.values.single());
    }

    pub fn inlines_negative_int_in_input_object(&self) {
        let inliner = mk_inliner(todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 129")));
        let result = inliner.shallow_inline(parse_field(todo!("translate StringTemplateExpression at Kotlin line 133")));
        let options = assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 135").java, result.arguments.single().value);
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 137").java, options.object_fields.single().value);
    }

    pub fn inlines_negative_int_in_directive(&self) {
        let inliner = mk_inliner(todo!("translate StringTemplateExpression at Kotlin line 143").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 147")));
        let result = inliner.shallow_inline(parse_field(todo!("translate StringTemplateExpression at Kotlin line 150")));
        assert_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 153").java, result.directives.single().arguments.single().value);
    }

    pub fn inlines_variables_nested_in_input_values(&self) {
        let inliner = mk_inliner(todo!("translate StringTemplateExpression at Kotlin line 161").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 170")));
        let original = parse_field(todo!("translate StringTemplateExpression at Kotlin line 173"));
        let inlined = inliner.shallow_inline(original);
        let options = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 179");
        options.should_contain_exactly_entries(map_of(todo!("translate BinaryExpression at Kotlin line 181")));
        inlined.collect_variable_references().should_be_empty();
    }

    pub fn applies_argument_defaults_and_removes_absent_arguments(&self) {
        let inliner = mk_inliner("type Query { f(defaulted: Int = 7, optional: Int, literal: Int): Int }".to_owned());
        let original = parse_field(todo!("translate StringTemplateExpression at Kotlin line 192"));
        let original_literal = original.arguments.todo!("translate CallExpression at Kotlin line 194");
        let result = inliner.shallow_inline(original);
        let arguments = result.arguments.todo!("translate CallExpression at Kotlin line 197");
        arguments.should_contain_exactly_entries(map_of(todo!("translate BinaryExpression at Kotlin line 201"), todo!("translate BinaryExpression at Kotlin line 202")));
        assert_same(original_literal, result.arguments.todo!("translate CallExpression at Kotlin line 205"));
    }

    pub fn inlines_directive_argument_variables(&self) {
        let parameters = mk_execution_parameters("extend type Query { f: Int }".to_owned(), todo!("translate BinaryExpression at Kotlin line 212"), todo!("translate StringTemplateExpression at Kotlin line 213"));
        let original = check_not_null(parameters.field).merged_field.single_field;
        let inlined = VariableInliner::new(parameters)::shallow_inline(original);
        let include_directive = inlined.directives.todo!("translate CallExpression at Kotlin line 218");
        assert_eq!(true, include_directive.arguments.single().value.raw_value());
        inlined.collect_variable_references().should_be_empty();
    }

    pub fn inlines_every_field_in_a_merged_field(&self) {
        let schema = mk_schema("type Query { f(value: Int!): Int }".to_owned());
        let inliner = mk_inliner("type Query { f(value: Int!): Int }".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 229")));
        let fields = parse_fields(todo!("translate StringTemplateExpression at Kotlin line 232"));
        let parent_defer = mk_defer("parent".to_owned());
        let child_defer = mk_defer("child".to_owned());
        let parent_usage = DeferUsage::new(parent_defer, None);
        let usages = vec![None, DeferUsage::new(child_defer, parent_usage)];
        let original = mk_collected_field("f".to_owned(), None, MergedField::new_merged_field(fields)::build(), vec![], FieldTypeChildPlans::empty, schema).todo!("translate CallExpression at Kotlin line 245");
        let inlined = inliner.shallow_inline(original);
        assert_eq!(2, inlined.merged_field.fields.len());
        inlined.merged_field.fields.todo!("translate CallExpression at Kotlin line 253").should_contain_exactly(3, 3);
        assert_eq!(usages, inlined.occurrences.todo!("translate CallExpression at Kotlin line 255"));
        assert_eq!(vec!["value".to_owned(), "value".to_owned()], original.merged_field.fields.todo!("translate CallExpression at Kotlin line 256"));
    }

    pub fn does_not_inline_variables_in_a_field_selection_set(&self) {
        let inliner = mk_inliner(todo!("translate StringTemplateExpression at Kotlin line 262").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 271"), todo!("translate BinaryExpression at Kotlin line 272")));
        let original = parse_field(todo!("translate StringTemplateExpression at Kotlin line 276").trim_indent());
        let inlined = inliner.shallow_inline(original);
        assert_eq!(1, inlined.arguments.single().value.raw_value());
        check_not_null(inlined.selection_set).collect_variable_references().should_contain_exactly_in_any_order("child".to_owned());
    }

    pub fn returns_original_nodes_when_no_variables_are_present(&self) {
        let inliner = mk_inliner("type Query { f(value: Int!): Int }".to_owned());
        let field = parse_field("{ f(value: 3) }".to_owned());
        let collected_field = mk_collected_field("f".to_owned(), None, MergedField::new_merged_field(field)::build(), vec![], FieldTypeChildPlans::empty, mk_schema("type Query { f(value: Int!): Int }".to_owned()));
        assert_same(field, inliner.shallow_inline(field));
        assert_same(collected_field, inliner.shallow_inline(collected_field));
    }

    fn mk_inliner(&self, schema_sdl: String, variables: HashMap<String, Option<KotlinAny>>) -> VariableInliner {
        let graph_ql_schema = mk_schema(schema_sdl);
        return VariableInliner::new(EngineSchema::new(graph_ql_schema), CoercedVariables::of(variables), GraphQLContext::get_default(), Locale::get_default(), graph_ql_schema.query_type.get_field_definition("f".to_owned()).arguments);
    }

    fn mk_schema(&self, schema_sdl: String, scalars: GraphQLScalarType) -> GraphQLSchema { SchemaGenerator::new()::make_executable_schema(SchemaParser::new()::parse(schema_sdl), if scalars.is_empty() {
        RuntimeWiring::mocked_wiring;
    } else {
        RuntimeWiring::new_runtime_wiring()::todo!("translate CallExpression at Kotlin line 336")::build();
    }) }

    fn assert_preserves_scalar(&self, scalar: GraphQLScalarType, value: KotlinAny) {
        let fixture = InliningFixture::new(mk_schema(todo!("translate StringTemplateExpression at Kotlin line 347").trim_indent(), scalar), parse_field(todo!("translate StringTemplateExpression at Kotlin line 353")));
        let variables = CoercedVariables::of(map_of(todo!("translate BinaryExpression at Kotlin line 355")));
        let expected = fixture.resolve(fixture.field, variables);
        let inlined = fixture.inline(variables);
        inlined.collect_variable_references().should_be_empty();
        assert_eq!(expected, fixture.resolve(inlined, CoercedVariables::empty_variables()));
    }

    fn parse_field(&self, query: String) -> Field { parse_fields(query).single() }

    fn parse_fields(&self, query: String) -> Vec<Field> { DocumentParser::parse(query)::get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 371").java)::single()::selection_set::selections::filter_is_instance() }
}

pub struct VariableInlinerTest_InliningFixture {
    pub schema: GraphQLSchema,
    pub field: Field,
    context: Inferred,
    locale: Inferred,
    field_definition: Inferred,
    inliner_schema: Inferred,
    code_registry: Inferred,
}

impl VariableInlinerTest_InliningFixture {
    pub fn new(schema: GraphQLSchema, field: Field) -> Self {
        Self { schema, field, context: GraphQLContext::get_default(), locale: Locale::get_default(), field_definition: schema.query_type.get_field_definition("f".to_owned()), inliner_schema: EngineSchema::new(schema), code_registry: schema.code_registry }
    }

    pub fn inline(&self, variables: CoercedVariables) -> Field { VariableInliner::new(self.inliner_schema, variables, self.context, self.locale, self.field_definition.arguments)::shallow_inline(self.field) }

    pub fn resolve(&self, field: Field, variables: CoercedVariables) -> HashMap<String, Option<KotlinAny>> { FieldExecutionHelpers::resolve_field_arguments(self.code_registry, self.field_definition, MergedField::new_merged_field(field)::build(), variables, self.context, self.locale) }
}
