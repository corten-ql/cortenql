// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/MissingResolverValidatorTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::tests::mocks::MockFieldUnbatchedResolverExecutor;
use vd_engine_api::tests::mocks::MockNodeBatchResolverExecutor;
use vd_engine_api::tests::mocks::MockSchema;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::field_resolver_dispatcher_impl::FieldResolverDispatcherImpl;
use crate::node_resolver_dispatcher_impl::NodeResolverDispatcherImpl;

// Kotlin line 15
pub struct MissingResolverValidatorTest {

}

impl MissingResolverValidatorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn passes_when_all_resolver_fields_have_dispatchers(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 19"));
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 27")), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        todo!("translate CallExpression at Kotlin line 37");
    }

    pub fn throws_when_field_resolver_is_missing(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 45"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        let exception = todo!("translate CallExpression at Kotlin line 59");
        assert_eq!(vec!["Query.greeting".to_owned()], exception.missing_field_resolvers);
        assert!(exception.missing_node_resolvers.is_empty());
    }

    pub fn throws_when_node_resolver_is_missing(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 69"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        let exception = todo!("translate CallExpression at Kotlin line 87");
        assert_eq!(vec!["User".to_owned()], exception.missing_node_resolvers);
        assert!(exception.missing_field_resolvers.is_empty());
    }

    pub fn reports_both_missing_field_and_node_resolvers(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 97"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        let exception = todo!("translate CallExpression at Kotlin line 116");
        assert_eq!(vec!["Query.greeting".to_owned()], exception.missing_field_resolvers);
        assert_eq!(vec!["User".to_owned()], exception.missing_node_resolvers);
    }

    pub fn skips_introspection_types(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 126"));
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 134")), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        todo!("translate CallExpression at Kotlin line 144");
    }

    pub fn passes_when_node_resolver_is_registered(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 152"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), map_of(todo!("translate BinaryExpression at Kotlin line 165")), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn fields_without_resolver_directive_are_not_checked(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 180"));
        let registry = DispatcherRegistry::Impl::new(map_of(todo!("translate BinaryExpression at Kotlin line 189")), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        todo!("translate CallExpression at Kotlin line 199");
    }

    pub fn exception_message_includes_sorted_field_and_type_names(&self) {
        let schema = MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 207"));
        let registry = DispatcherRegistry::Impl::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new());
        let validator = MissingResolverValidator::new(schema);
        let exception = todo!("translate CallExpression at Kotlin line 226");
        assert!(todo!("translate PostfixExpression at Kotlin line 229").contains("Query.alpha, Query.zebra".to_owned()));
        assert!(todo!("translate PostfixExpression at Kotlin line 230").contains("User".to_owned()));
    }
}
