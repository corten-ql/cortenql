// Draft only. Source core/shared/mapping/src/main/kotlin/viaduct/mapping/graphql/GJValueConv.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 24
pub struct GJValueConv {
    null_value: Inferred,
    byte: Conv<Value<KotlinAny>, Value>,
    big_decimal: Conv<Value<KotlinAny>, Value>,
    big_integer: Conv<Value<KotlinAny>, Value>,
    short: Conv<Value<KotlinAny>, Value>,
    int: Conv<Value<KotlinAny>, Value>,
    long: Conv<Value<KotlinAny>, Value>,
    float: Conv<Value<KotlinAny>, Value>,
    boolean: Conv<Value<KotlinAny>, Value>,
    string: Conv<Value<KotlinAny>, Value>,
    date: Conv<Value<KotlinAny>, Value>,
    date_time: Conv<Value<KotlinAny>, Value>,
    time: Conv<Value<KotlinAny>, Value>,
}

impl GJValueConv {
    pub fn new() -> Self {
        Self { null_value: NullValue::of(), byte: Conv::new(todo!("translate LambdaExpression at Kotlin line 48"), todo!("translate LambdaExpression at Kotlin line 49"), "byte".to_owned()), big_decimal: Conv::new(todo!("translate LambdaExpression at Kotlin line 54"), todo!("translate LambdaExpression at Kotlin line 64"), "bigDecimal".to_owned()), big_integer: Conv::new(todo!("translate LambdaExpression at Kotlin line 69"), todo!("translate LambdaExpression at Kotlin line 79"), "bigInteger".to_owned()), short: Conv::new(todo!("translate LambdaExpression at Kotlin line 84"), todo!("translate LambdaExpression at Kotlin line 85"), "short".to_owned()), int: Conv::new(todo!("translate LambdaExpression at Kotlin line 90"), todo!("translate LambdaExpression at Kotlin line 91"), "int".to_owned()), long: Conv::new(todo!("translate LambdaExpression at Kotlin line 96"), todo!("translate LambdaExpression at Kotlin line 97"), "long".to_owned()), float: Conv::new(todo!("translate LambdaExpression at Kotlin line 102"), todo!("translate LambdaExpression at Kotlin line 110"), "float".to_owned()), boolean: Conv::new(todo!("translate LambdaExpression at Kotlin line 122"), todo!("translate LambdaExpression at Kotlin line 123"), "boolean".to_owned()), string: Conv::new(todo!("translate LambdaExpression at Kotlin line 155"), todo!("translate LambdaExpression at Kotlin line 156"), "string".to_owned()), date: Conv::new(todo!("translate LambdaExpression at Kotlin line 161"), todo!("translate LambdaExpression at Kotlin line 165"), "date".to_owned()), date_time: Conv::new(todo!("translate LambdaExpression at Kotlin line 173"), todo!("translate LambdaExpression at Kotlin line 177"), "dateTime".to_owned()), time: Conv::new(todo!("translate LambdaExpression at Kotlin line 185"), todo!("translate LambdaExpression at Kotlin line 189"), "time".to_owned()) }
    }

    pub fn invoke(&self, type_: GraphQLType) -> Conv<Value<KotlinAny>, Value> { Builder::new()::build(type_) }

    fn non_null(&self, inner: Conv<Value<KotlinAny>, Value>) -> Conv<Value<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 36"), todo!("translate LambdaExpression at Kotlin line 40"), format!("nonNull-{}", inner)) }

    fn enum_(&self, name: String) -> Conv<Value<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 129"), todo!("translate LambdaExpression at Kotlin line 130"), format!("enum:{}", name)) }

    fn nullable(&self, inner: Conv<Value<KotlinAny>, Value>) -> Conv<Value<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 136"), todo!("translate LambdaExpression at Kotlin line 143"), format!("nullable-{}", inner)) }

    fn array(&self, item: Conv<Value<KotlinAny>, Value>) -> Conv<Value<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 198"), todo!("translate LambdaExpression at Kotlin line 206"), format!("array-{}", item)) }

    fn object_value(&self, name: String, fields: HashMap<String, Conv<Value<KotlinAny>, Value>>) -> Conv<Value<KotlinAny>, Value> { Conv::new(todo!("translate LambdaExpression at Kotlin line 222"), todo!("translate LambdaExpression at Kotlin line 230"), format!("object:{}", name)) }

    fn throw_unsupported(&self, type_: GraphQLType) -> ! { todo!("map exception to Result at Kotlin line 293") }
}

pub struct GJValueConv_Builder {
    memo: Inferred,
}

impl GJValueConv_Builder {
    pub fn new() -> Self {
        Self { memo: ConvMemo::new() }
    }

    pub fn build(&self, type_: GraphQLType) -> Conv<Value<KotlinAny>, Value> { mk(type_).todo!("translate CallExpression at Kotlin line 244") }

    fn mk(&self, type_: GraphQLType, is_nullable: bool) -> Conv<Value<KotlinAny>, Value> {
        let conv = todo!("translate WhenExpression at Kotlin line 250");
        return if is_nullable {
            nullable(conv);
        } else {
            conv;
        };
    }
}
