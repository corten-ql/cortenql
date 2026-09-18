// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/JsonConv.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::conv_memo::ConvMemo;
use vd_shared_mapping::ir::IR;

// Kotlin line 25
pub struct JsonConv {
    object_mapper: Inferred,
    typename: String,
    boolean: Conv<bool, Boolean>,
    int: Conv<Number, Number>,
    big_decimal: Conv<Number, Number>,
    big_integer: Conv<Number, Number>,
    byte: Conv<Number, Number>,
    short: Conv<Number, Number>,
    long: Conv<Number, Number>,
    float: Conv<Number, Number>,
    string: Conv<String, String>,
    date: Conv<String, Time>,
    instant: Conv<String, Time>,
    time: Conv<String, Time>,
    backing_data: Conv<Option<KotlinAny>, Value>,
}

impl JsonConv {
    pub fn new() -> Self {
        Self { object_mapper: ObjectMapper::new()::enable(DeserializationFeature::use_big_decimal_for_floats)::enable(DeserializationFeature::use_big_integer_for_ints), typename: "__typename".to_owned(), boolean: Conv::new(todo!("translate LambdaExpression at Kotlin line 135"), todo!("translate LambdaExpression at Kotlin line 136"), "boolean".to_owned()), int: Conv::new(todo!("translate LambdaExpression at Kotlin line 142"), todo!("translate LambdaExpression at Kotlin line 143"), "int".to_owned()), big_decimal: Conv::new(todo!("translate LambdaExpression at Kotlin line 149"), todo!("translate LambdaExpression at Kotlin line 153"), "bigDecimal".to_owned()), big_integer: Conv::new(todo!("translate LambdaExpression at Kotlin line 159"), todo!("translate LambdaExpression at Kotlin line 160"), "bigInteger".to_owned()), byte: Conv::new(todo!("translate LambdaExpression at Kotlin line 166"), todo!("translate LambdaExpression at Kotlin line 167"), "byte".to_owned()), short: Conv::new(todo!("translate LambdaExpression at Kotlin line 173"), todo!("translate LambdaExpression at Kotlin line 174"), "short".to_owned()), long: Conv::new(todo!("translate LambdaExpression at Kotlin line 180"), todo!("translate LambdaExpression at Kotlin line 181"), "long".to_owned()), float: Conv::new(todo!("translate LambdaExpression at Kotlin line 187"), todo!("translate LambdaExpression at Kotlin line 188"), "float".to_owned()), string: Conv::new(todo!("translate LambdaExpression at Kotlin line 194"), todo!("translate LambdaExpression at Kotlin line 195"), "string".to_owned()), date: Conv::new(todo!("translate LambdaExpression at Kotlin line 201"), todo!("translate LambdaExpression at Kotlin line 202"), "date".to_owned()), instant: Conv::new(todo!("translate LambdaExpression at Kotlin line 208"), todo!("translate LambdaExpression at Kotlin line 209"), "instant".to_owned()), time: Conv::new(todo!("translate LambdaExpression at Kotlin line 215"), todo!("translate LambdaExpression at Kotlin line 216"), "time".to_owned()), backing_data: Conv::new(todo!("translate LambdaExpression at Kotlin line 222"), todo!("translate LambdaExpression at Kotlin line 223"), "backingData".to_owned()) }
    }

    pub fn invoke(&self, schema: EngineSchema, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, add_json_typename_field: AddJsonTypenameField) -> Conv<String, Value> { Builder::new(schema, add_json_typename_field)::build(type_, selection_set) }

    fn json(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<String, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 74"), todo!("translate LambdaExpression at Kotlin line 75"), format!("json-{}", inner)) }

    fn list(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Vec<Option<KotlinAny>>, List> { Conv::new(todo!("translate LambdaExpression at Kotlin line 81"), todo!("translate LambdaExpression at Kotlin line 82"), format!("list-{}", inner)) }

    fn obj(&self, name: String, selection_convs: HashMap<String, Conv<Option<KotlinAny>, Value>>, add_json_typename_field: AddJsonTypenameField) -> Conv<HashMap<String, Option<KotlinAny>>, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 92"), todo!("translate LambdaExpression at Kotlin line 100"), format!("obj-{}", name)) }

    fn abstract_(&self, name: String, concretes: HashMap<String, Conv<HashMap<String, Option<KotlinAny>>, Object>>) -> Conv<HashMap<String, Option<KotlinAny>>, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 118"), todo!("translate LambdaExpression at Kotlin line 125"), format!("abstract-{}", name)) }

    fn enum_(&self, name: String, values: HashSet<String>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 232"), todo!("translate LambdaExpression at Kotlin line 237"), format!("enum-{}", name)) }

    fn non_nullable(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 247"), todo!("translate LambdaExpression at Kotlin line 248"), format!("nonNullable-{}", inner)) }

    fn nullable(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 257"), todo!("translate LambdaExpression at Kotlin line 264"), format!("nullable-{}", inner)) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonConv_AddJsonTypenameField {
    Always,
    Never
}

pub struct JsonConv_Builder {
    pub schema: EngineSchema,
    pub add_json_typename_field: AddJsonTypenameField,
    conv_memo: Inferred,
    pub as_any_conv: Conv<Option<KotlinAny>, Value>,
}

impl JsonConv_Builder {
    pub fn new(schema: EngineSchema, add_json_typename_field: AddJsonTypenameField) -> Self {
        Self { schema, add_json_typename_field, conv_memo: ConvMemo::new(), as_any_conv: todo!("derive property at Kotlin line 354") }
    }

    pub fn build(&self, type_: GraphQLType, selection_set: Option<EngineSelectionSet>) -> Conv<String, Value> { json(mk(type_, selection_set)).todo!("translate CallExpression at Kotlin line 282") }

    fn mk(&self, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, is_nullable: bool) -> Conv<Option<KotlinAny>, Value> {
        let conv = todo!("translate WhenExpression at Kotlin line 291");
        return if is_nullable {
            nullable(conv.as_any_conv);
        } else {
            conv.as_any_conv;
        };
    }
}
