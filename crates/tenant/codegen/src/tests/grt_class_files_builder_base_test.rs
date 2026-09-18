// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/GRTClassFilesBuilderBaseTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::root_field_call::RootFieldCall;
use vd_tenant_api::object_base::ObjectBase;
use vd_tenant_api::tests::execution_context_mocks::MockInternalContext;
use vd_tenant_api::tests::execution_context_mocks::MockResolverExecutionContext;
use vd_tenant_api::root_object_field::RootObjectField;
use vd_tenant_api::arguments::Arguments;
use vd_tenant_api::query::Query;
use vd_engine_api::tests::mocks::create_schema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use vd_shared_utils::timer::Timer;

// Kotlin line 24
pub struct GRTClassFilesBuilderBaseTest {
    root_field_directives: String,
}

impl GRTClassFilesBuilderBaseTest {
    pub fn new() -> Self {
        Self { root_field_directives: todo!("translate StringTemplateExpression at Kotlin line 37").trim_indent() }
    }

    fn create_builder(&self, schema: ViaductSchema) -> GRTClassFilesBuilder {
        let args = CodeGenArgs::new(None, "test.pkg".to_owned(), false, false, None, 0, 1, Timer::new(), ViaductBaseTypeMapper::new(schema));
        return GRTClassFilesBuilder::new(args);
    }

    fn property(&self, name: String) -> Option<KotlinAny> { java_class.get_method(todo!("translate StringTemplateExpression at Kotlin line 101")).invoke(self) }

    pub fn is_query_type_returns_true_for_query_root_type(&self) {
        let schema = create_schema("".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 110");
        todo!("translate CallExpression at Kotlin line 111");
    }

    pub fn is_query_type_returns_false_for_non_query_type(&self) {
        let schema = create_schema("type User { name: String }".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122");
        todo!("translate CallExpression at Kotlin line 123");
    }

    pub fn is_mutation_type_returns_true_for_mutation_root_type(&self) {
        let schema = create_schema("".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let mutation_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 135");
        todo!("translate CallExpression at Kotlin line 136");
    }

    pub fn is_mutation_type_returns_false_for_non_mutation_type(&self) {
        let schema = create_schema("type User { name: String }".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let user_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 147");
        todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn is_subscription_type_returns_false_when_no_subscription_defined(&self) {
        let schema = create_schema("type User { name: String }".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 160");
        todo!("translate CallExpression at Kotlin line 161");
    }

    pub fn init_schema_for_test_sets_schema_correctly(&self) {
        let schema = create_schema("".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 173");
        todo!("translate CallExpression at Kotlin line 174");
    }

    pub fn query_is_not_mutation_or_subscription_type(&self) {
        let schema = create_schema("".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let query_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 185");
        todo!("translate CallExpression at Kotlin line 186");
    }

    pub fn mutation_is_not_query_or_subscription_type(&self) {
        let schema = create_schema("".to_owned());
        let builder = create_builder(schema);
        builder.init_schema_for_test(schema);
        let mutation_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 199");
        todo!("translate CallExpression at Kotlin line 200");
    }

    pub fn root_field_references_expose_all_arguments_through_lambda_receiver(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 210").trim_indent());
        let class_loader = create_builder(schema).add_all(schema).build_class_loader();
        let factory_class = class_loader.load_class("test.pkg.ProductFactory".to_owned());
        let fields_class = class_loader.load_class(format!("test.pkg.ProductFactory\{}", fields));
        let arguments_class = class_loader.load_class(format!("test.pkg.ProductFactory\{}", create_arguments));
        let call_class = class_loader.load_class(format!("test.pkg.ProductFactory\{}", create_root_field_call));
        let query_class = class_loader.load_class("test.pkg.Query".to_owned());
        assert!(todo!("translate ClassLiteralExpression at Kotlin line 228").java.is_assignable_from(factory_class));
        assert!(todo!("translate ClassLiteralExpression at Kotlin line 229").java.is_assignable_from(query_class));
        assert!(fields_class.declared_methods.todo!("translate CallExpression at Kotlin line 230"));
        let companion = factory_class.get_field("Companion".to_owned()).get(None);
        assert_not_null(companion);
        let create_methods = companion.java_class.declared_methods.todo!("translate CallExpression at Kotlin line 233");
        assert_eq!(1, create_methods.len());
        assert_eq!("kotlin.jvm.functions.Function1".to_owned(), create_methods.single().parameter_types.single().name);
        assert!(create_methods.todo!("translate CallExpression at Kotlin line 236"));
        assert!(todo!("translate ClassLiteralExpression at Kotlin line 237").java.is_assignable_from(call_class));
        assert_eq!("viaduct.api.reflect.RootObjectField".to_owned(), call_class.declared_methods.todo!("translate CallExpression at Kotlin line 240").return_type.name);
        assert_eq!("viaduct.api.context.ExecutionContext".to_owned(), call_class.declared_methods.todo!("translate CallExpression at Kotlin line 244").parameter_types.single().name);
        assert_eq!(set_of("required".to_owned(), "optional".to_owned(), "enabled".to_owned()), arguments_class.declared_methods.todo!("translate CallExpression at Kotlin line 248").todo!("translate CallExpression at Kotlin line 248").to_set());
    }

    pub fn root_field_references_expose_required_primitive_arguments_through_lambda_receiver(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 255").trim_indent());
        let class_loader = create_builder(schema).add_all(schema).build_class_loader();
        let factory_class = class_loader.load_class("test.pkg.ProductFactory".to_owned());
        let arguments_class = class_loader.load_class(format!("test.pkg.ProductFactory\{}", create_arguments));
        let companion = factory_class.get_field("Companion".to_owned()).get(None);
        let create_method = companion.java_class.declared_methods.todo!("translate CallExpression at Kotlin line 270");
        let count_method = arguments_class.declared_methods.todo!("translate CallExpression at Kotlin line 271");
        assert_eq!("kotlin.jvm.functions.Function1".to_owned(), create_method.parameter_types.single().name);
        assert_eq!(vec![todo!("translate ClassLiteralExpression at Kotlin line 274").java_primitive_type], count_method.parameter_types.to_list());
    }

    pub fn root_field_references_without_arguments_reuse_one_call_instance(&self) {
        let fixture = RootFieldFixture::new(todo!("translate StringTemplateExpression at Kotlin line 280").trim_indent());
        let call_class = fixture.class_loader.load_class(format!("test.pkg.ProductFactory\{}", create_root_field_call));
        let first_call = fixture.call("create".to_owned());
        let second_call = fixture.call("create".to_owned());
        assert_same(call_class.get_field("INSTANCE".to_owned()).get(None), first_call);
        assert_same(first_call, second_call);
        assert_eq!("create".to_owned(), first_call.field().name);
        assert_same(Arguments::no_arguments, fixture.arguments(first_call));
    }

    pub fn root_field_reference_forwards_required_optional_and_defaulted_arguments(&self) {
        let fixture = RootFieldFixture::new(todo!("translate StringTemplateExpression at Kotlin line 302").trim_indent());
        let call = fixture.todo!("translate CallExpression at Kotlin line 311");
        let arguments = fixture.arguments(call);
        assert_eq!("create".to_owned(), call.field().name);
        assert_eq!("required-value".to_owned(), arguments.property("required".to_owned()));
        assert_eq!("optional-value".to_owned(), arguments.property("optional".to_owned()));
        assert_eq!(false, arguments.property("enabled".to_owned()));
    }

    pub fn root_field_reference_forwards_list_and_input_object_arguments(&self) {
        let fixture = RootFieldFixture::new(todo!("translate StringTemplateExpression at Kotlin line 326").trim_indent());
        let kind = fixture.enum_constant("ProductKind".to_owned(), "PHYSICAL".to_owned());
        let product = fixture.todo!("translate CallExpression at Kotlin line 337");
        let call = fixture.todo!("translate CallExpression at Kotlin line 341");
        let arguments = fixture.arguments(call);
        let kinds = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 347");
        let captured_product = todo!("translate PostfixExpression at Kotlin line 348");
        assert_same(kind, kinds.single());
        assert_eq!("Desk".to_owned(), captured_product.property("name".to_owned()));
    }

    pub fn root_field_reference_preserves_case_sensitive_and_keyword_field_names(&self) {
        let fixture = RootFieldFixture::new(todo!("translate StringTemplateExpression at Kotlin line 356").trim_indent());
        assert_eq!("URL".to_owned(), fixture.call("URL".to_owned()).field().name);
        assert_eq!("when".to_owned(), fixture.call("when".to_owned()).field().name);
    }
}

pub struct GRTClassFilesBuilderBaseTest_RootFieldFixture {
    pub sdl: String,
    codegen_schema: Inferred,
    pub class_loader: Inferred,
    factory_class: Inferred,
    companion: Inferred,
    pub context: Inferred,
}

impl GRTClassFilesBuilderBaseTest_RootFieldFixture {
    pub fn new(sdl: String) -> Self {
        Self { sdl, codegen_schema: create_schema(format!("{}\n{}", root_field_directives, sdl)), class_loader: create_builder(self.codegen_schema).add_all(self.codegen_schema).build_class_loader(), factory_class: self.class_loader.load_class("test.pkg.ProductFactory".to_owned()), companion: self.factory_class.get_field("Companion".to_owned()).get(None), context: MockResolverExecutionContext::new(MockInternalContext::create(create_engine_schema(sdl), "test.pkg".to_owned(), self.class_loader)) }
    }

    pub fn call(&self, field_name: String, configure: Box<dyn Fn(Inferred) -> Option<Inferred>>) -> RootFieldCall<KotlinAny> {
        let method = self.companion.java_class.declared_methods.todo!("translate CallExpression at Kotlin line 74");
        let result = if configure == None {
            method.invoke(self.companion);
        } else {
            method.invoke(self.companion, configure);
        };
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 80");
    }

    pub fn arguments(&self, call: RootFieldCall<KotlinAny>) -> Arguments { call.arguments(self.context) }

    pub fn build_input(&self, type_name: String, configure: Box<dyn Fn(KotlinAny) -> ()>) -> KotlinAny {
        let builder_class = self.class_loader.load_class(format!("test.pkg.{}\{}", type_name, builder));
        let builder = builder_class.get_constructor(todo!("translate ClassLiteralExpression at Kotlin line 90").java).new_instance(self.context);
        configure(builder);
        return builder_class.get_method("build".to_owned()).invoke(builder);
    }

    pub fn enum_constant(&self, type_name: String, value: String) -> KotlinAny { self.class_loader.load_class(format!("test.pkg.{}", type_name)).enum_constants.todo!("translate CallExpression at Kotlin line 98") }
}
