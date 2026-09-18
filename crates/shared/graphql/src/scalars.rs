// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/Scalars.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 23
pub struct Scalars {
    pub date_time_scalar: GraphQLScalarType,
    pub json: GraphQLScalarType,
    long_max: Inferred,
    long_min: Inferred,
    pub graph_ql_long: GraphQLScalarType,
    pub backing_data: GraphQLScalarType,
    pub viaduct_standard_scalars: Inferred,
}

impl Scalars {
    pub fn new() -> Self {
        Self { date_time_scalar: GraphQLScalarType::new_scalar()::name(ExtendedScalars::date_time::name)::description(ExtendedScalars::date_time::description)::coercing(todo!("translate ObjectLiteralExpression at Kotlin line 38"))::build(), json: ExtendedScalars::json, long_max: BigInteger::value_of(Long::max_value), long_min: BigInteger::value_of(Long::min_value), graph_ql_long: GraphQLScalarType::new_scalar()::name("Long".to_owned())::description("Long type that serializes/deserializes to/from a string.".to_owned())::coercing(todo!("translate ObjectLiteralExpression at Kotlin line 122"))::build(), backing_data: GraphQLScalarType::new_scalar()::name("BackingData".to_owned())::description("Custom scalar type for private fields".to_owned())::coercing(todo!("translate ObjectLiteralExpression at Kotlin line 223"))::build(), viaduct_standard_scalars: set_of(ExtendedScalars::date, ExtendedScalars::graph_ql_big_decimal, ExtendedScalars::graph_ql_big_integer, ExtendedScalars::graph_ql_byte, ExtendedScalars::graph_ql_short, self.json, ExtendedScalars::time, self.backing_data, self.date_time_scalar, self.graph_ql_long) }
    }

    fn is_number_ish(&self, input: KotlinAny) -> bool { todo!("translate IsExpression at Kotlin line 261") || todo!("translate IsExpression at Kotlin line 261") }

    fn type_name(&self, input: Option<KotlinAny>) -> String { if input == None {
        "null".to_owned();
    } else {
        input.java_class.simple_name;
    } }
}
