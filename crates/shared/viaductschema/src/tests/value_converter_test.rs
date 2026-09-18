// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/ValueConverterTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::scalars::Scalars;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 41
pub struct ValueConverterTest {
    viaduct_schema: ViaductSchema,
    default_values: HashMap<String, Option<KotlinAny>>,
    effective_default_values: HashMap<String, Option<KotlinAny>>,
}

impl ValueConverterTest {
    pub fn new() -> Self {
        Self { viaduct_schema: todo!("derive property at Kotlin line 149"), default_values: todo!("derive property at Kotlin line 150"), effective_default_values: todo!("derive property at Kotlin line 151") }
    }

    pub fn setup(&self) {
        let registry = read_types(schema);
        let graph_ql_schema = SchemaGenerator::new()::make_executable_schema(registry, RuntimeWiring::new_runtime_wiring()::todo!("translate CallExpression at Kotlin line 158")::build());
        self.viaduct_schema = ViaductSchema::from_graph_ql_schema(graph_ql_schema);
        self.default_values = map_of(todo!("translate BinaryExpression at Kotlin line 163"), todo!("translate BinaryExpression at Kotlin line 164"), todo!("translate BinaryExpression at Kotlin line 165"), todo!("translate BinaryExpression at Kotlin line 166"), todo!("translate BinaryExpression at Kotlin line 167"), todo!("translate BinaryExpression at Kotlin line 168"), todo!("translate BinaryExpression at Kotlin line 169"), todo!("translate BinaryExpression at Kotlin line 170"), todo!("translate BinaryExpression at Kotlin line 171"), todo!("translate BinaryExpression at Kotlin line 177"), todo!("translate BinaryExpression at Kotlin line 178"), todo!("translate BinaryExpression at Kotlin line 179"), todo!("translate BinaryExpression at Kotlin line 180"), todo!("translate BinaryExpression at Kotlin line 181"), todo!("translate BinaryExpression at Kotlin line 182"), todo!("translate BinaryExpression at Kotlin line 183"), todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185"), todo!("translate BinaryExpression at Kotlin line 186"), todo!("translate BinaryExpression at Kotlin line 187"), todo!("translate BinaryExpression at Kotlin line 188"));
        self.effective_default_values = self.default_values + self.viaduct_schema.cases().todo!("translate CallExpression at Kotlin line 198").todo!("translate CallExpression at Kotlin line 199");
    }

    fn xform(&self, value: Option<KotlinAny>) -> Option<KotlinAny> {
        return todo!("translate WhenExpression at Kotlin line 209");
    }

    fn assert_values_equal(&self, expected: Option<KotlinAny>, actual: Option<KotlinAny>) {
        assert_eq!(xform(expected), xform(actual));
    }

    fn type_of(&self, key: String) -> GraphQLInputType { todo!("translate WhenExpression at Kotlin line 242") }

    fn expr(&self, name: String) -> GraphQLInputType { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 248") }

    pub fn test_default_and_effective_default_functions(&self) -> Vec<DynamicTest> { self.viaduct_schema.cases(true).todo!("translate CallExpression at Kotlin line 252") }

    pub fn convert_literal_values(&self) -> Vec<DynamicTest> {
        let inputs = map_of(todo!("translate BinaryExpression at Kotlin line 274"), todo!("translate BinaryExpression at Kotlin line 275"), todo!("translate BinaryExpression at Kotlin line 276"), todo!("translate BinaryExpression at Kotlin line 277"), todo!("translate BinaryExpression at Kotlin line 278"), todo!("translate BinaryExpression at Kotlin line 279"), todo!("translate BinaryExpression at Kotlin line 280"), todo!("translate BinaryExpression at Kotlin line 281"), todo!("translate BinaryExpression at Kotlin line 282"), todo!("translate BinaryExpression at Kotlin line 288"));
        return inputs.todo!("translate CallExpression at Kotlin line 290");
    }

    pub fn convert_external_values(&self) -> Vec<DynamicTest> {
        let inputs = map_of(todo!("translate BinaryExpression at Kotlin line 302"), todo!("translate BinaryExpression at Kotlin line 303"), todo!("translate BinaryExpression at Kotlin line 304"), todo!("translate BinaryExpression at Kotlin line 305"), todo!("translate BinaryExpression at Kotlin line 306"), todo!("translate BinaryExpression at Kotlin line 307"), todo!("translate BinaryExpression at Kotlin line 308"), todo!("translate BinaryExpression at Kotlin line 309"), todo!("translate BinaryExpression at Kotlin line 310"), todo!("translate BinaryExpression at Kotlin line 311"), todo!("translate BinaryExpression at Kotlin line 312"));
        return inputs.todo!("translate CallExpression at Kotlin line 314");
    }

    pub fn convert_external_scalar_values_using_registered_coercers(&self) {
        todo!("translate NamedFunction at Kotlin line 325");
        assert_converts("String".to_owned(), None, NullValue::of());
        assert_converts("String".to_owned(), "a".to_owned(), StringValue::new("a".to_owned()));
        assert_converts("Boolean".to_owned(), true, BooleanValue::new(true));
        LocalDate::max::todo!("translate CallExpression at Kotlin line 337");
        assert_converts("Date".to_owned(), "2026-11-19".to_owned(), StringValue::new("2026-11-19".to_owned()));
        Instant::parse("2026-11-19T12:34:56.123456789Z".to_owned())::todo!("translate CallExpression at Kotlin line 341");
        assert_converts("DateTime".to_owned(), "2026-11-19T14:34:56.123456789+02:00".to_owned(), StringValue::new("2026-11-19T14:34:56.123456789+02:00".to_owned()));
        assert_converts("Float".to_owned(), 3.14, FloatValue::of(3.14));
        assert_converts("Int".to_owned(), 42, IntValue::of(42));
        assert_converts("Long".to_owned(), 42i64, IntValue::of(42));
        assert_converts("Short".to_owned(), 42.to_short(), IntValue::of(42));
        assert_converts("ID".to_owned(), "a".to_owned(), StringValue::of("a".to_owned()));
        OffsetTime::max::todo!("translate CallExpression at Kotlin line 350");
        assert_converts("Time".to_owned(), "10:15:30.123456789-05:30".to_owned(), StringValue::new("10:15:30.123456789-05:30".to_owned()));
    }

    pub fn graph_ql_java_validates_programmatic_temporal_defaults(&self) {
        todo!("translate ForExpression at Kotlin line 358");
    }

    pub fn convert_distinguishes_unset_null_literal_external_and_internal_defaults(&self) {
        let type_ = expr("String".to_owned());
        assert_null(ValueConverter::convert(type_, InputValueWithState::not_set));
        assert_eq!(ViaductSchema::null, ValueConverter::convert(type_, InputValueWithState::new_external_value(None)));
        assert_eq!(ViaductSchema::null, ValueConverter::convert(type_, InputValueWithState::new_internal_value(None)));
        todo!("translate ForExpression at Kotlin line 378");
    }
}

pub struct ValueConverterTest_Companion {
    schema: String,
    null_standin: Inferred,
    key: String,
}

impl ValueConverterTest_Companion {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 44").trim_indent(), null_standin: Any::new(), key: todo!("derive property at Kotlin line 99") }
    }

    fn cases(&self, all_elements: bool) -> Vec<HasDefaultValue> { types.values.todo!("translate CallExpression at Kotlin line 109").todo!("translate CallExpression at Kotlin line 109") }

    fn assert_value_equals(&self, a: Option<Value<KotlinAny>>, b: Option<Value<KotlinAny>>) {
        todo!("translate WhenExpression at Kotlin line 127");
    }
}
