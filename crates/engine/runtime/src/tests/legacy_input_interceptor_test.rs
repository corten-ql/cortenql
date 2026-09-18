// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/graphql_java/LegacyInputInterceptorTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::scalars::Scalars;

// Kotlin line 16
pub struct LegacyInputInterceptorTest {

}

impl LegacyInputInterceptorTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_intercept(&self, expected: Option<KotlinAny>, original_value: Option<KotlinAny>, type_: GraphQLInputType) {
        let intercepted = LegacyInputInterceptor::intercept(original_value, type_, GraphQLContext::get_default(), Locale::get_default());
        assert_eq!(expected, intercepted);
    }

    pub fn date_time(&self) {
        assert_intercept(None, None, Scalars::date_time_scalar);
        assert_intercept("1970-01-01T00:00:00.000Z".to_owned(), Instant::epoch, Scalars::date_time_scalar);
        assert_intercept("1970-01-01T00:00:00.000Z".to_owned(), OffsetDateTime::of(LocalDateTime::of_epoch_second(0i64, 0, ZoneOffset::utc), ZoneOffset::utc), Scalars::date_time_scalar);
    }

    pub fn long(&self) {
        assert_intercept(None, None, Scalars::graph_ql_long);
        assert_intercept("0".to_owned(), 0i64, Scalars::graph_ql_long);
        assert_intercept("9223372036854775807".to_owned(), Long::max_value, Scalars::graph_ql_long);
    }

    pub fn enum_(&self) {
        GraphQLEnumType::new_enum()::name("Enum".to_owned())::value("A".to_owned())::value("B".to_owned())::build()::todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn builtins(&self) {
        assert_intercept(0, "0".to_owned(), GJScalars::graph_ql_int);
        assert_intercept(true, "true".to_owned(), GJScalars::graph_ql_boolean);
        assert_intercept(1.2, "1.2".to_owned(), GJScalars::graph_ql_float);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyInputInterceptorTest_Enum {
    A,
    B
}
