// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/EngineValueConv.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::conv_memo::ConvMemo;
use vd_shared_mapping::ir::IR;

// Kotlin line 25
pub struct EngineValueConv {
    object_mapper: Inferred,
    pub byte: Conv<Option<KotlinAny>, Value>,
    pub big_decimal: Conv<Option<KotlinAny>, Value>,
    pub big_integer: Conv<Option<KotlinAny>, Value>,
    pub short: Conv<Option<KotlinAny>, Value>,
    pub int: Conv<Option<KotlinAny>, Value>,
    pub long: Conv<Option<KotlinAny>, Value>,
    pub float: Conv<Option<KotlinAny>, Value>,
    pub boolean: Conv<Option<KotlinAny>, Value>,
    pub date: Conv<Option<KotlinAny>, Value>,
    pub date_time: Conv<Option<KotlinAny>, Value>,
    pub time: Conv<Option<KotlinAny>, Value>,
    pub string: Conv<Option<KotlinAny>, Value>,
    pub json: Conv<Option<KotlinAny>, Value>,
    pub backing_data: Conv<Option<KotlinAny>, Value>,
    pub enum_: Conv<Option<KotlinAny>, Value>,
}

impl EngineValueConv {
    pub fn new() -> Self {
        Self { object_mapper: ObjectMapper::new(), byte: Conv::new(todo!("translate LambdaExpression at Kotlin line 103"), todo!("translate LambdaExpression at Kotlin line 104"), "byte".to_owned()), big_decimal: Conv::new(todo!("translate LambdaExpression at Kotlin line 110"), todo!("translate LambdaExpression at Kotlin line 111"), "bigDecimal".to_owned()), big_integer: Conv::new(todo!("translate LambdaExpression at Kotlin line 117"), todo!("translate LambdaExpression at Kotlin line 118"), "bigInteger".to_owned()), short: Conv::new(todo!("translate LambdaExpression at Kotlin line 124"), todo!("translate LambdaExpression at Kotlin line 125"), "short".to_owned()), int: Conv::new(todo!("translate LambdaExpression at Kotlin line 131"), todo!("translate LambdaExpression at Kotlin line 132"), "int".to_owned()), long: Conv::new(todo!("translate LambdaExpression at Kotlin line 138"), todo!("translate LambdaExpression at Kotlin line 139"), "long".to_owned()), float: Conv::new(todo!("translate LambdaExpression at Kotlin line 145"), todo!("translate LambdaExpression at Kotlin line 146"), "float".to_owned()), boolean: Conv::new(todo!("translate LambdaExpression at Kotlin line 152"), todo!("translate LambdaExpression at Kotlin line 153"), "boolean".to_owned()), date: Conv::new(todo!("translate LambdaExpression at Kotlin line 159"), todo!("translate LambdaExpression at Kotlin line 160"), "date".to_owned()), date_time: Conv::new(todo!("translate LambdaExpression at Kotlin line 166"), todo!("translate LambdaExpression at Kotlin line 167"), "dateTime".to_owned()), time: Conv::new(todo!("translate LambdaExpression at Kotlin line 173"), todo!("translate LambdaExpression at Kotlin line 174"), "time".to_owned()), string: Conv::new(todo!("translate LambdaExpression at Kotlin line 180"), todo!("translate LambdaExpression at Kotlin line 181"), "string".to_owned()), json: Conv::new(todo!("translate LambdaExpression at Kotlin line 189"), todo!("translate LambdaExpression at Kotlin line 190"), "json".to_owned()), backing_data: Conv::new(todo!("translate LambdaExpression at Kotlin line 197"), todo!("translate LambdaExpression at Kotlin line 197"), "backingData".to_owned()), enum_: Conv::new(todo!("translate LambdaExpression at Kotlin line 259"), todo!("translate LambdaExpression at Kotlin line 260")) }
    }

    pub fn invoke(&self, schema: EngineSchema, type_: GraphQLType, selection_set: Option<EngineSelectionSet>) -> Conv<Option<KotlinAny>, Value> { Builder::new(schema)::build(type_, selection_set) }

    pub fn nullable(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 62"), todo!("translate LambdaExpression at Kotlin line 69")) }

    pub fn non_null(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 80"), todo!("translate LambdaExpression at Kotlin line 84")) }

    pub fn list(&self, inner: Conv<Option<KotlinAny>, Value>) -> Conv<Option<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 92"), todo!("translate LambdaExpression at Kotlin line 96")) }

    pub fn engine_object_data(&self, gql_type: GraphQLObjectType, engine_data_conv: Conv<HashMap<String, Option<KotlinAny>>, Object>) -> Conv<Sync, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 204"), todo!("translate LambdaExpression at Kotlin line 208")) }

    pub fn obj(&self, name: String, convs: HashMap<String, Conv<Option<KotlinAny>, Value>>, key_map: Map) -> Conv<HashMap<String, Option<KotlinAny>>, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 228"), todo!("translate LambdaExpression at Kotlin line 242")) }

    pub fn abstract_(&self, concrete_convs: HashMap<String, Conv<Sync, Object>>) -> Conv<Sync, Object> { Conv::new(todo!("translate LambdaExpression at Kotlin line 265"), todo!("translate LambdaExpression at Kotlin line 270")) }
}

pub struct EngineValueConv_Builder {
    pub schema: EngineSchema,
    memo: Inferred,
}

impl EngineValueConv_Builder {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema, memo: ConvMemo::new() }
    }

    pub fn build(&self, type_: GraphQLType, selection_set: Option<EngineSelectionSet>) -> Conv<Option<KotlinAny>, Value> { mk(type_, selection_set).todo!("translate CallExpression at Kotlin line 282") }

    fn mk(&self, type_: GraphQLType, selection_set: Option<EngineSelectionSet>, is_nullable: bool) -> Conv<Option<KotlinAny>, Value> {
        let conv = todo!("translate WhenExpression at Kotlin line 289");
        return if is_nullable {
            nullable(conv);
        } else {
            conv;
        };
    }

    fn throw_unsupported(&self, type_: GraphQLType) -> ! { todo!("map exception to Result at Kotlin line 355") }
}
