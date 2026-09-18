// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/kotlingen/bytecode/ObjectGenTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::st_utils::STContents;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::config::cfg;

// Kotlin line 10
pub struct ObjectGenTest {
    nested_namespace_sdl: String,
}

impl ObjectGenTest {
    pub fn new() -> Self {
        Self { nested_namespace_sdl: todo!("translate StringTemplateExpression at Kotlin line 78").trim_indent() }
    }

    fn gen_object(&self, sdl: String, typename: String) -> STContents {
        let schema = mk_schema(sdl);
        let builder = mk_kotlin_grt_files_builder(schema);
        return builder.object_kotlin_gen(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 17"));
    }

    pub fn generates_reflection(&self) {
        let result = gen_object("type Query { x: Int }".to_owned(), "Query".to_owned()).to_string();
        assert!(result.contains("object Reflection : viaduct.api.reflect.Type<pkg.Query>".to_owned()));
        assert!(result.contains("object Fields".to_owned()));
    }

    pub fn root_composite_field_emitted_for_root_type_with_composite_non_list_return(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 29").trim_indent();
        let result = gen_object(sdl, "Query".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 34")), "Should emit RootObjectField for root composite field".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 35")), "Should use RootObjectFieldImpl".to_owned());
        assert!(result.contains("pkg.Query_Foo_Arguments".to_owned()), "Should include Arguments type".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 37")), "Should include rootFieldPath with single element".to_owned());
    }

    pub fn root_composite_field_with_no_args_uses_no_arguments(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 42").trim_indent();
        let result = gen_object(sdl, "Query".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 47")), "Should emit RootObjectField for zero-arg root composite field".to_owned());
        assert!(result.contains(cfg.arguments_no_arguments.to_string().replace('$', '.')), "Should use Arguments.NoArguments for zero-arg field".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 49")), "Should include rootFieldPath".to_owned());
    }

    pub fn root_composite_field_on_namespace_type_has_correct_path(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 54").trim_indent();
        let result = gen_object(sdl, "Factories".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 61")), "Should emit RootObjectField on namespace type".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 62")), "Should include full path from Query through namespace".to_owned());
    }

    pub fn root_composite_field_on_deeply_nested_namespace_type_has_correct_path(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 67").trim_indent();
        let result = gen_object(sdl, "ProductFactory".to_owned()).to_string();
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 75")), "Should include full path through two namespace levels".to_owned());
    }

    pub fn root_field_call_generated_at_each_namespace_depth(&self) {
        let on_bar = gen_object(self.nested_namespace_sdl, "Bar".to_owned()).to_string();
        assert!(on_bar.contains("viaduct.api.context.RootFieldCall<pkg.Foo>".to_owned()), "Namespace type directly under Query should get a RootFieldCall".to_owned());
        assert!(on_bar.contains(todo!("translate StringTemplateExpression at Kotlin line 100")), "Call on Bar should carry a two-segment path".to_owned());
        let on_baz = gen_object(self.nested_namespace_sdl, "Baz".to_owned()).to_string();
        assert!(on_baz.contains("viaduct.api.context.RootFieldCall<pkg.Foo>".to_owned()), "Namespace type nested under another should get a RootFieldCall".to_owned());
        assert!(on_baz.contains(todo!("translate StringTemplateExpression at Kotlin line 104")), "Call on Baz should carry the full path through both namespaces".to_owned());
    }

    pub fn root_field_call_generated_for_query_declared_field(&self) {
        let on_query = gen_object(self.nested_namespace_sdl, "Query".to_owned()).to_string();
        assert!(on_query.contains("FooRootFieldCall".to_owned()), "Field declared directly on Query should get a RootFieldCall".to_owned());
        assert!(on_query.contains(todo!("translate StringTemplateExpression at Kotlin line 111")), "Query-declared call should carry a single-segment path".to_owned());
        assert!(on_query.contains("BarRootFieldCall".to_owned()), "Namespace pointer on Query gets a call under the shared trigger".to_owned());
    }

    pub fn root_field_call_requires_a_non_list_object_field(&self) {
        let on_bar = gen_object(self.nested_namespace_sdl, "Bar".to_owned()).to_string();
        assert!(on_bar.contains("FooRootFieldCall".to_owned()), "Object field with @resolver should get a call".to_owned());
        assert!(on_bar.contains("QuxRootFieldCall".to_owned()), "Object field gets a call whether or not it carries @resolver".to_owned());
        assert!(on_bar.contains("BazRootFieldCall".to_owned()), "Namespace pointer is an object field, so it gets a call too".to_owned());
        assert_false(on_bar.contains("NameRootFieldCall".to_owned()), "Scalar output type should get no call".to_owned());
        assert_false(on_bar.contains("FoosRootFieldCall".to_owned()), "List output type should get no call".to_owned());
    }

    pub fn root_field_reference_exposes_all_arguments_through_lambda_receiver(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 128").trim_indent();
        let result = gen_object(sdl, "ProductFactory".to_owned()).to_string();
        assert!(result.contains("companion object".to_owned()));
        assert!(result.contains("configure: CreateArguments.() -> Unit".to_owned()));
        assert!(result.contains("fun required(value: kotlin.String): CreateArguments".to_owned()));
        assert!(result.contains("fun optional(value: kotlin.String?): CreateArguments".to_owned()));
        assert!(result.contains("fun enabled(value: kotlin.Boolean): CreateArguments".to_owned()));
        assert!(result.contains("viaduct.api.context.RootFieldCall<pkg.Product>".to_owned()));
        assert!(result.contains("internal class CreateRootFieldCall(".to_owned()));
        assert!(result.contains("override fun field(): viaduct.api.reflect.RootObjectField<*, pkg.Product, viaduct.api.types.Arguments>".to_owned()));
        assert!(result.contains("context: viaduct.api.context.ExecutionContext".to_owned()));
        assert_false(result.contains("rootFieldRef".to_owned()));
        assert!(result.contains("arguments.required(value)".to_owned()));
        assert!(result.contains("arguments.optional(value)".to_owned()));
        assert!(result.contains("configure.invoke(CreateArguments(arguments))".to_owned()));
        assert_false(result.contains("required: kotlin.String".to_owned()));
        assert_false(result.contains(".required(required)".to_owned()));
        assert_false(result.contains("configure?.invoke".to_owned()));
        assert_false(result.contains("class FactoryMethods".to_owned()));
        assert_false(result.contains("optional: kotlin.String? = null".to_owned()));
    }

    pub fn root_field_reference_maps_list_and_input_object_arguments_as_input_types(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 162").trim_indent();
        let result = gen_object(sdl, "ProductFactory".to_owned()).to_string();
        assert!(result.contains("fun kinds(value: kotlin.collections.List<out pkg.ProductKind>): CreateArguments".to_owned()));
        assert!(result.contains("fun product(value: pkg.ProductInput): CreateArguments".to_owned()));
    }

    pub fn root_field_reference_without_arguments_is_an_object(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 182").trim_indent();
        let result = gen_object(sdl, "ProductFactory".to_owned()).to_string();
        assert!(result.contains("fun create(): viaduct.api.context.RootFieldCall<pkg.Product> = CreateRootFieldCall".to_owned()));
        assert!(result.contains("internal object CreateRootFieldCall".to_owned()));
        assert_false(result.contains("CreateRootFieldCall()".to_owned()));
    }

    pub fn namespace_type_with_no_resolvers_emits_root_field_calls(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 201").trim_indent();
        let result = gen_object(sdl, "ProductFactory".to_owned()).to_string();
        assert!(result.contains("companion object".to_owned()), "Should emit a companion object to host the call".to_owned());
        assert!(result.contains("CreateRootFieldCall".to_owned()), "Should emit a call for the object field".to_owned());
    }

    pub fn root_enum_field_stays_composite_field_not_root_object_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 216").trim_indent();
        let result = gen_object(sdl, "Query".to_owned()).to_string();
        assert_false(result.contains(todo!("translate StringTemplateExpression at Kotlin line 221")), "Should NOT emit RootObjectField for enum field".to_owned());
    }

    pub fn root_list_composite_field_stays_composite_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 226").trim_indent();
        let result = gen_object(sdl, "Query".to_owned()).to_string();
        assert_false(result.contains(todo!("translate StringTemplateExpression at Kotlin line 231")), "Should NOT emit RootObjectField for list field".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 232")), "Should use CompositeField for list field".to_owned());
    }

    pub fn non_root_composite_field_stays_composite_field(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 237").trim_indent();
        let result = gen_object(sdl, "Foo".to_owned()).to_string();
        assert_false(result.contains(todo!("translate StringTemplateExpression at Kotlin line 243")), "Should NOT emit RootObjectField for non-root type".to_owned());
        assert!(result.contains(todo!("translate StringTemplateExpression at Kotlin line 244")), "Should use CompositeField for non-root type".to_owned());
    }

    pub fn scalar_field_on_root_stays_field(&self) {
        let result = gen_object("type Query { x: Int }".to_owned(), "Query".to_owned()).to_string();
        assert_false(result.contains(todo!("translate StringTemplateExpression at Kotlin line 250")), "Should NOT emit RootObjectField for scalar field".to_owned());
    }

    pub fn generates_to_builder_method(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 255").trim_indent();
        let result = gen_object(sdl, "User".to_owned()).to_string();
        assert!(result.contains("fun toBuilder(): Builder =".to_owned()));
        assert!(result.contains("Builder(__context, __engineObject.type, toBuilderEOD())".to_owned()));
    }

    pub fn generates_builder_with_two_constructors(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 267").trim_indent();
        let result = gen_object(sdl, "User".to_owned()).to_string();
        assert!(result.contains("constructor(context: ExecutionContext)".to_owned()));
        assert!(result.contains("internal constructor(".to_owned()));
        assert!(result.contains("context: InternalContext".to_owned()));
        assert!(result.contains("type: graphql.schema.GraphQLObjectType".to_owned()));
        assert!(result.contains("baseEngineObjectData: EngineObjectData.Sync".to_owned()));
    }

    pub fn connection_builder_accepts_ordinary_execution_context(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 284").trim_indent();
        let result = gen_object(sdl, "PostConnection".to_owned()).to_string();
        assert!(result.contains("operator fun invoke(context: ExecutionContext".to_owned()));
        assert!(result.contains("constructor(context: ExecutionContext)".to_owned()));
        assert!(result.contains("context as ExecutionContext".to_owned()));
        assert_false(result.contains("ConnectionFieldExecutionContext".to_owned()));
        assert_false(result.contains("ConnectionArguments".to_owned()));
    }

    pub fn object_builder_put_returns_its_concrete_type(&self) {
        let result = gen_object("type Query { name: String }".to_owned(), "Query".to_owned()).to_string();
        assert!(result.contains("final override fun put(name: String, value: Any?): Builder".to_owned()));
    }

    pub fn connection_builder_put_returns_its_concrete_type(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 318").trim_indent();
        let result = gen_object(sdl, "PostConnection".to_owned()).to_string();
        assert!(result.contains("final override fun put(name: String, value: Any?): Builder".to_owned()));
    }
}
