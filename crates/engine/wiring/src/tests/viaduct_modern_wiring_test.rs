// Draft only. Source core/engine/wiring/src/test/kotlin/viaduct/engine/ViaductModernWiringTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;

// Kotlin line 15
pub struct ViaductModernWiringTest {

}

impl ViaductModernWiringTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn it_uses_property_data_fetcher_to_fetch_a_field(&self) {
        let wiring = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let field_wiring_env = mockk();
        let data_fetcher = wiring.get_default_data_fetcher(field_wiring_env);
        let result = data_fetcher.get(DataFetchingEnvironmentImpl::new_data_fetching_environment()::merged_field(MergedField::new_merged_field()::fields(vec![Field::new_field()::name("foo".to_owned())::build()])::build())::field_definition(GraphQLFieldDefinition::new_field_definition()::name("foo".to_owned())::type_(GraphQLObjectType::new_object()::name("FooType".to_owned()))::build())::source(map_of(todo!("translate BinaryExpression at Kotlin line 39")))::build());
        assert_eq!("fooResult".to_owned(), result);
    }

    pub fn it_returns_null_for_a_null_field(&self) {
        let wiring = ViaductWiringFactory::new(DefaultCoroutineInterop);
        let field_wiring_env = mockk();
        let data_fetcher = wiring.get_default_data_fetcher(field_wiring_env);
        let result = data_fetcher.get(DataFetchingEnvironmentImpl::new_data_fetching_environment()::merged_field(MergedField::new_merged_field()::fields(vec![Field::new_field()::name("foo".to_owned())::build()])::build())::field_definition(GraphQLFieldDefinition::new_field_definition()::name("foo".to_owned())::type_(GraphQLObjectType::new_object()::name("FooType".to_owned()))::build())::source(map_of(todo!("translate BinaryExpression at Kotlin line 70")))::build());
        assert_eq!(None, result);
    }

    pub fn it_builds_a_runtime_wiring(&self) {
        let runtime_wiring = ViaductWiringFactory::build_runtime_wiring(DefaultCoroutineInterop);
        assert!(todo!("translate IsExpression at Kotlin line 81"));
    }
}
