// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/spi/ProxyResolverFactoryTest.kt
use std::collections::{HashMap, HashSet};
use crate::engine_execution_context::EngineExecutionContext;
use crate::required_selection_set::RequiredSelectionSet;
use crate::resolver_metadata::ResolverMetadata;
use crate::resolver_instrumentation_context::ResolverInstrumentationContext;

// Kotlin line 14
pub struct ProxyResolverFactoryTest {

}

impl ProxyResolverFactoryTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn no_op_proxy_field_returns_null(&self) {
        let executor = mockk();
        assert_null(ProxyResolverFactory::no_op::proxy_field(executor));
    }

    pub fn no_op_proxy_node_returns_null(&self) {
        let executor = mockk();
        assert_null(ProxyResolverFactory::no_op::proxy_node(executor));
    }

    pub fn field_resolver_variable_definitions_default_to_empty(&self) {
        let executor = todo!("translate ObjectLiteralExpression at Kotlin line 29");
        assert_same(VariableFromArgumentDefinitions::empty, executor.argument_variables);
        assert_same(VariableFromFieldDefinitions::empty, executor.object_field_variables);
        assert_same(VariableFromFieldDefinitions::empty, executor.query_field_variables);
        assert_null(executor.variables_from_function_provider);
    }

    pub fn declarative_variable_definitions_expose_their_variable_names(&self) {
        let argument_variables = VariableFromArgumentDefinitions::new(map_of(todo!("translate BinaryExpression at Kotlin line 52")));
        let field_variables = VariableFromFieldDefinitions::new(map_of(todo!("translate BinaryExpression at Kotlin line 53")));
        assert_eq!("argumentVariable".to_owned(), argument_variables.variable_names.single());
        assert_eq!("fieldVariable".to_owned(), field_variables.variable_names.single());
        assert!(VariableFromArgumentDefinitions::empty::variable_names::is_empty());
        assert!(VariableFromFieldDefinitions::empty::variable_names::is_empty());
    }
}
