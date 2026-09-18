// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/FieldResolverGeneratorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::viaduct_schema_extensions::mutation_namespace_type_names;

// Kotlin line 18
pub struct FieldResolverGeneratorTest {

}

impl FieldResolverGeneratorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn dotted_module_ownership_generates_only_its_field_and_node_resolver_bases(&self, output_dir: File) {
        let sources = MultiSourceReader::new_multi_source_reader()::reader(StringReader::new(todo!("translate StringTemplateExpression at Kotlin line 29").trim_indent() + "\n".to_owned()), "viaduct/schema/application/source/schema.graphqls".to_owned())::reader(StringReader::new(todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent() + "\n".to_owned()), "viaduct/schema/module/catalog.pricing/generated/dev.example.plugin/schema.graphqls".to_owned())::reader(StringReader::new(todo!("translate StringTemplateExpression at Kotlin line 48").trim_indent() + "\n".to_owned()), "viaduct/schema/module/catalog.inventory/source/schema.graphqls".to_owned())::build();
        let schema = ViaductSchema::from_type_definition_registry(SchemaParser::new()::parse(sources));
        vec![todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 57"), todo!("translate BinaryExpression at Kotlin line 57")].todo!("translate CallExpression at Kotlin line 57");
    }

    fn mk_schema(&self, sdl: String) -> ViaductSchema {
        let tdr = SchemaParser::new()::parse(sdl);
        return ViaductSchema::from_type_definition_registry(tdr);
    }

    fn gen_(&self, sdl: String, type_name: String) -> String {
        let schema = mk_schema(sdl);
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 92");
        let contents = gen_resolver(type_name, type_.fields, "pkg.tenant".to_owned(), "viaduct.api.grts".to_owned(), ViaductBaseTypeMapper::new(schema), "Query".to_owned(), "Mutation".to_owned());
        return contents.to_string().replace("\r\n".to_owned(), "\n".to_owned());
    }

    pub fn verifies_that_field_resolvergenerator_function_runs_succesfully(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 99").trim_indent();
        let schema = mk_schema(sdl);
        todo!("translate CallExpression at Kotlin line 109");
    }

    pub fn generates_resolver_classes(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 128").trim_indent(), "Subject".to_owned());
        assert!(contents.starts_with("package pkg.tenant.resolverbases\n".to_owned()));
        assert_false(contents.contains("MutationExecutionContext".to_owned()));
        assert!(contents.contains("object SubjectResolvers ".to_owned()));
        assert!(contents.contains("class Field ".to_owned()));
        assert!(contents.contains("viaduct.api.internal.BaseUnbatchedFieldResolver".to_owned()));
        assert!(contents.contains("abstract suspend fun resolve(ctx: Context)".to_owned()));
        assert!(contents.contains("final override suspend fun invokeFieldResolver(".to_owned()));
        assert!(contents.contains("resolve(Context(context as viaduct.api.context.FieldExecutionContext".to_owned()));
        assert_false(contents.contains("batchResolve".to_owned()));
        assert_false(contents.contains("SelectiveFieldExecutionContext".to_owned()));
        assert_false(contents.contains("fun selections()".to_owned()));
    }

    pub fn generates_batch_resolver_when_is_batching_is_true(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 155").trim_indent(), "Subject".to_owned());
        assert!(contents.contains("@ResolverFor(typeName = \"Subject\", fieldName = \"field\", isSelective = false, isBatching = true)".to_owned()));
        assert!(contents.contains("viaduct.api.internal.BaseBatchedFieldResolver".to_owned()));
        assert!(contents.contains("abstract suspend fun batchResolve(contexts: List<Context>)".to_owned()));
        assert!(contents.contains("final override suspend fun invokeFieldBatchResolver(".to_owned()));
        assert!(contents.contains("contexts.map { Context(it as viaduct.api.context.FieldExecutionContext".to_owned()));
        assert_false(contents.contains("abstract suspend fun resolve(ctx: Context)".to_owned()));
    }

    pub fn generates_mutation_resolvers(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 178").trim_indent(), "Mutation".to_owned());
        assert!(contents.contains("MutationFieldExecutionContext".to_owned()));
        assert_false(contents.contains("batchResolve".to_owned()));
    }

    pub fn generates_mutation_resolvers_with_custom_mutation_type_name(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 191").trim_indent();
        let schema = mk_schema(sdl);
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 203");
        let contents_with_correct_name = gen_resolver("CustomMutation".to_owned(), type_.fields, "pkg.tenant".to_owned(), "viaduct.api.grts".to_owned(), ViaductBaseTypeMapper::new(schema), "CustomQuery".to_owned(), "CustomMutation".to_owned()).to_string();
        assert!(contents_with_correct_name.contains("MutationFieldExecutionContext".to_owned()), "Should generate MutationFieldExecutionContext when mutationTypeName matches".to_owned());
        let contents_with_wrong_name = gen_resolver("CustomMutation".to_owned(), type_.fields, "pkg.tenant".to_owned(), "viaduct.api.grts".to_owned(), ViaductBaseTypeMapper::new(schema), "CustomQuery".to_owned(), "Mutation".to_owned()).to_string();
        assert_false(contents_with_wrong_name.contains("MutationFieldExecutionContext".to_owned()), "Should NOT generate MutationFieldExecutionContext when mutationTypeName doesn't match".to_owned());
    }

    pub fn generates_resolvers_with_custom_query_type_name(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 238").trim_indent();
        let schema = mk_schema(sdl);
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 246");
        let contents_with_correct_name = gen_resolver("AppQuery".to_owned(), type_.fields, "pkg.tenant".to_owned(), "viaduct.api.grts".to_owned(), ViaductBaseTypeMapper::new(schema), "AppQuery".to_owned(), "Mutation".to_owned()).to_string();
        assert!(contents_with_correct_name.contains("viaduct.api.grts.AppQuery".to_owned()), "Should reference AppQuery in FieldExecutionContext".to_owned());
        assert_false(contents_with_correct_name.contains("viaduct.api.grts.Query".to_owned()), "Should NOT reference default Query type".to_owned());
        let contents_with_default_name = gen_resolver("AppQuery".to_owned(), type_.fields, "pkg.tenant".to_owned(), "viaduct.api.grts".to_owned(), ViaductBaseTypeMapper::new(schema), "Query".to_owned(), "Mutation".to_owned()).to_string();
        assert!(contents_with_default_name.contains("viaduct.api.grts.Query".to_owned()), "Should reference default Query type when queryTypeName not provided".to_owned());
    }

    pub fn generates_backing_data_resolver(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent(), "Subject".to_owned());
        assert!(contents.contains("abstract suspend fun resolve(ctx: Context): kotlin.Any".to_owned()));
    }

    pub fn generates_connection_field_execution_context_for_connection_fields(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 306").trim_indent(), "Subject".to_owned());
        assert!(contents.contains("ConnectionFieldExecutionContext".to_owned()));
        assert!(contents.contains("ConnectionFieldExecutionContext<viaduct.api.grts.Subject, viaduct.api.grts.Query, viaduct.api.grts.Subject_Books_Arguments, viaduct.api.grts.BookConnection>".to_owned()));
        assert!(contents.contains("FieldExecutionContext<viaduct.api.grts.Subject, viaduct.api.grts.Query,".to_owned()));
        assert!(contents.contains("class Books ".to_owned()));
        assert!(contents.contains("class Title ".to_owned()));
    }

    pub fn generates_ordinary_resolver_context_for_connection_fields_without_pagination_arguments(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 352").trim_indent(), "Subject".to_owned());
        assert!(contents.contains("viaduct.api.FieldResolverBase<".to_owned()));
        assert!(contents.contains("FieldExecutionContext<viaduct.api.grts.Subject, viaduct.api.grts.Query, viaduct.api.grts.Subject_Books_Arguments, viaduct.api.grts.BookConnection>".to_owned()));
        assert!(contents.contains("FieldExecutionContext<viaduct.api.grts.Subject, viaduct.api.grts.Query, viaduct.api.types.Arguments.NoArguments, viaduct.api.grts.BookConnection>".to_owned()));
        assert_false(contents.contains("viaduct.api.ConnectionResolverBase<".to_owned()));
        assert_false(contents.contains("ConnectionFieldExecutionContext".to_owned()));
    }

    pub fn generates_selective_field_contexts_when_resolver_is_selective(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 399").trim_indent(), "Query".to_owned());
        assert!(contents.contains("@ResolverFor(typeName = \"Query\", fieldName = \"foo\", isSelective = true, isBatching = false)".to_owned()));
        assert!(contents.contains("FieldExecutionContext<viaduct.api.grts.Query, viaduct.api.grts.Query, viaduct.api.types.Arguments.NoArguments, viaduct.api.grts.Foo> by inner, viaduct.api.context.SelectiveFieldExecutionContext<viaduct.api.grts.Foo>".to_owned()));
        assert!(contents.contains("override fun selections(): viaduct.api.select.SelectionSet<viaduct.api.grts.Foo>".to_owned()));
        assert!(contents.contains("viaduct.api.context.ResolverOwnedSelectionsContext<viaduct.api.grts.Foo>".to_owned()));
        assert!(contents.contains("override fun ownedSelections(): viaduct.api.select.SelectionSet<viaduct.api.grts.Foo>".to_owned()));
    }

    pub fn selective_non_composite_contexts_expose_selections_without_an_output_fragment(&self) {
        let contents = gen_(todo!("translate StringTemplateExpression at Kotlin line 425").trim_indent(), "Query".to_owned());
        assert!(contents.contains("SelectiveFieldExecutionContext<viaduct.api.types.CompositeOutput.NotComposite>".to_owned()));
        assert!(contents.contains("override fun selections(): viaduct.api.select.SelectionSet<viaduct.api.types.CompositeOutput.NotComposite>".to_owned()));
        assert_false(contents.contains("ResolverOwnedSelectionsContext".to_owned()));
        assert_false(contents.contains("ownedSelections()".to_owned()));
    }

    pub fn errors_when_is_batching_is_true_on_a_standard_mutation_field(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 447").trim_indent());
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 453");
        todo!("translate CallExpression at Kotlin line 454");
    }

    pub fn errors_when_is_batching_is_true_on_a_custom_mutation_type_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 461").trim_indent();
        let schema = mk_schema(sdl);
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 468");
        todo!("translate CallExpression at Kotlin line 469");
    }

    pub fn errors_when_is_selective_is_true_on_a_standard_mutation_field(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 477").trim_indent());
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 483");
        todo!("translate CallExpression at Kotlin line 484");
    }

    pub fn errors_when_is_selective_is_true_on_a_custom_mutation_type_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 491").trim_indent();
        let schema = mk_schema(sdl);
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 498");
        todo!("translate CallExpression at Kotlin line 499");
    }

    pub fn errors_when_is_selective_is_true_on_a_mutation_namespace_type_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 506").trim_indent();
        let schema = mk_schema(sdl);
        let namespace_names = schema.mutation_namespace_type_names();
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 515");
        todo!("translate CallExpression at Kotlin line 516");
    }

    pub fn errors_when_is_batching_is_true_on_a_mutation_namespace_type_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 523").trim_indent();
        let schema = mk_schema(sdl);
        let namespace_names = schema.mutation_namespace_type_names();
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 532");
        todo!("translate CallExpression at Kotlin line 533");
    }

    pub fn allows_is_selective_on_a_query_namespace_type_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 542").trim_indent();
        let schema = mk_schema(sdl);
        let namespace_names = schema.mutation_namespace_type_names();
        assert!(namespace_names.is_empty(), "Query namespace must not be treated as a mutation namespace".to_owned());
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 553");
        let contents = todo!("translate CallExpression at Kotlin line 554");
        assert!(contents.contains("isSelective = true".to_owned()));
    }

    pub fn errors_when_the_legacy_selective_alias_is_true_on_a_mutation_field(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 564").trim_indent());
        let type_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 570");
        todo!("translate CallExpression at Kotlin line 571");
    }

    pub fn generates_resolvers_that_return_id_scalars(&self) {
        gen_(todo!("translate StringTemplateExpression at Kotlin line 579").trim_indent(), "Query".to_owned()).todo!("translate CallExpression at Kotlin line 585");
        gen_(todo!("translate StringTemplateExpression at Kotlin line 590").trim_indent(), "Query".to_owned()).todo!("translate CallExpression at Kotlin line 599");
    }
}
