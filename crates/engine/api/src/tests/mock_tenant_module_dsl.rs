// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/mocks/MockTenantModuleDSL.kt
use std::collections::{HashMap, HashSet};
use crate::checker_metadata::CheckerMetadata;
use crate::coordinate::Coordinate;
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_schema::EngineSchema;
use crate::execution_attribution::ExecutionAttribution;
use crate::selection_set_variable::FromArgumentVariable;
use crate::required_selection_set::RequiredSelectionSet;
use crate::variables_resolver::VariablesResolver;
use crate::selections_parser::SelectionsParser;
use crate::checker_executor::CheckerExecutor;
use crate::field_resolver_executor::FieldResolverExecutor;
use crate::node_resolver_executor::NodeResolverExecutor;
use crate::variable_definitions::VariableFromArgumentDefinitions;
use crate::variable_definitions::VariableFromFunctionDefinitions;

// Kotlin line 21
pub struct TenantModuleBootstrapperDsl {

}

impl TenantModuleBootstrapperDsl {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 51
pub struct MockTenantModuleDSL<F> {
    pub schema: EngineSchema,
    pub fac: F,
    pub checker_executors: Inferred,
    pub type_checker_executors: Inferred,
    pub field_resolver_executors: Inferred,
    pub node_resolver_executors: Inferred,
    pub query_type: GraphQLObjectType,
}

impl<F> MockTenantModuleDSL<F> {
    pub fn new(schema: EngineSchema, fac: F) -> Self {
        Self { schema, fac, checker_executors: HashMap::new(), type_checker_executors: HashMap::new(), field_resolver_executors: vec![], node_resolver_executors: vec![], query_type: todo!("derive property at Kotlin line 169") }
    }

    pub fn create(&self) -> Inferred { MockTenantModuleBootstrapper::new(self.schema, self.field_resolver_executors, self.node_resolver_executors, self.checker_executors, self.type_checker_executors) }

    pub fn create_engine_test_module(&self) -> EngineTestModule { EngineTestModule::new(self.schema, self.field_resolver_executors, self.node_resolver_executors, self.checker_executors, self.type_checker_executors) }

    fn put_if_missing_or_fail<K, V>(&self, key: K, value: Box<dyn Fn() -> V>) {
        if self.contains(key) {
            todo!("map exception to Result at Kotlin line 154");
        };
        self[key] = value();
    }

    fn put_if_missing_or_fail<K, V>(&self, key: K, value: Box<dyn Fn() -> V>) {
        if self.todo!("translate CallExpression at Kotlin line 163") {
            todo!("map exception to Result at Kotlin line 164");
        };
        self.add(Pair::new(key, value()));
    }

    pub fn field_with_value(&self, coord: Coordinate, value: Option<KotlinAny>) {
        self.field_resolver_executors.todo!("translate CallExpression at Kotlin line 175");
    }

    pub fn field(&self, coord: Coordinate, block: Inferred) -> Inferred { block(FieldScope::new(coord)) }

    pub fn type_(&self, type_name: String, block: Inferred) -> Inferred { block(TypeScope::new(type_name)) }
}

pub struct MockTenantModuleDSL_FieldScope {
    pub coord: Coordinate,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
    pub field_type: GraphQLOutputType,
    pub resolver_id: String,
}

impl MockTenantModuleDSL_FieldScope {
    pub fn new(coord: Coordinate) -> Self {
        Self { coord, schema: todo!("derive property at Kotlin line 192"), fac: todo!("derive property at Kotlin line 194"), query_type: todo!("derive property at Kotlin line 195"), object_type: todo!("derive property at Kotlin line 196"), field_type: todo!("derive property at Kotlin line 197"), resolver_id: todo!("derive property at Kotlin line 198") }
    }

    pub fn value(&self, value: Option<KotlinAny>) {
        todo!("translate CallExpression at Kotlin line 201");
    }

    pub fn value_from_context(&self, fn_: Box<dyn Fn(EngineExecutionContext) -> Option<KotlinAny>>) {
        todo!("translate CallExpression at Kotlin line 207");
    }

    pub fn resolver_executor(&self, block: Inferred) {
        field_resolver_executors.todo!("translate CallExpression at Kotlin line 213");
    }

    pub fn resolver(&self, block: Inferred) {
        todo!("translate CallExpression at Kotlin line 222");
    }

    pub fn checker_executor(&self, block: Inferred) {
        checker_executors.todo!("translate CallExpression at Kotlin line 259");
    }

    pub fn checker(&self, block: Inferred) {
        todo!("translate CallExpression at Kotlin line 268");
    }
}

pub struct MockTenantModuleDSL_FieldScope_SelectionsScope {
    type_name: String,
    pub object_selections_text: String,
    pub for_checker: bool,
    pub function_providers: Inferred,
    variable_providers: Vec<VariablesResolver>,
    pub coord: Coordinate,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
    pub field_type: GraphQLOutputType,
}

impl MockTenantModuleDSL_FieldScope_SelectionsScope {
    pub fn new(type_name: String, object_selections_text: String, for_checker: bool) -> Self {
        Self { type_name, object_selections_text, for_checker, function_providers: vec![], variable_providers: vec![], coord: todo!("derive property at Kotlin line 285"), schema: todo!("derive property at Kotlin line 287"), fac: todo!("derive property at Kotlin line 288"), query_type: todo!("derive property at Kotlin line 289"), object_type: todo!("derive property at Kotlin line 290"), field_type: todo!("derive property at Kotlin line 291") }
    }

    pub fn variables(&self, names: String, rss: Option<RequiredSelectionSet>, resolve_fn: VariablesResolverFn) {
        self.variable_providers.add(MockVariablesResolver::new(names, rss, resolve_fn));
        if rss == None {
            self.function_providers.add(todo!("translate ObjectLiteralExpression at Kotlin line 300"));
        };
    }

    pub fn to_rss(&self, attribution: ExecutionAttribution, argument_variables: HashMap<String, String>) -> RequiredSelectionSet {
        let selections = SelectionsParser::parse(self.type_name, self.object_selections_text);
        let argument_variable_resolvers = VariablesResolver::from_selection_set_variables(selections, selections, argument_variables.todo!("translate CallExpression at Kotlin line 320"), self.for_checker, attribution);
        return RequiredSelectionSet::new(selections, self.variable_providers + argument_variable_resolvers, self.for_checker, attribution);
    }
}

pub struct MockTenantModuleDSL_FieldScope_ResolverScope {
    pub object_selections: Option<SelectionsScope>,
    pub query_selections: Option<SelectionsScope>,
    pub argument_variable_definitions: Inferred,
    pub resolver_name: String,
    pub unbatched_resolve_fn: Option<FieldUnbatchedResolverFn>,
    pub batch_resolve_fn: Option<FieldBatchResolverFn>,
    pub resolver_id: String,
    pub coord: Coordinate,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
    pub field_type: GraphQLOutputType,
}

impl MockTenantModuleDSL_FieldScope_ResolverScope {
    pub fn new() -> Self {
        Self { object_selections: None, query_selections: None, argument_variable_definitions: HashMap::new(), resolver_name: "mock-resolver-name".to_owned(), unbatched_resolve_fn: None, batch_resolve_fn: None, resolver_id: self.coord.first + ".".to_owned() + self.coord.second, coord: todo!("derive property at Kotlin line 379"), schema: todo!("derive property at Kotlin line 381"), fac: todo!("derive property at Kotlin line 382"), query_type: todo!("derive property at Kotlin line 383"), object_type: todo!("derive property at Kotlin line 384"), field_type: todo!("derive property at Kotlin line 385") }
    }

    pub fn argument_variables(&self, variables: (String, String)) {
        self.argument_variable_definitions.put_all(variables);
    }

    pub fn argument_variables_provider(&self) -> Inferred { VariableFromArgumentDefinitions::new(self.argument_variable_definitions) }

    pub fn function_variables_provider(&self) -> Option<VariableFromFunctionDefinitions> {
        let providers = list_of_not_null(self.object_selections, self.query_selections).todo!("translate CallExpression at Kotlin line 350");
        if providers.is_empty() { return None };
        return todo!("translate ObjectLiteralExpression at Kotlin line 352");
    }

    pub fn object_selections(&self, object_selections_text: String) -> Inferred { object_selections(object_selections_text, todo!("translate LambdaExpression at Kotlin line 387")) }

    pub fn object_selections(&self, object_selections_text: String, block: Inferred) {
        self.object_selections = self.SelectionsScope::new(self.coord.first, object_selections_text, false).todo!("translate CallExpression at Kotlin line 393");
    }

    pub fn query_selections(&self, query_selections_text: String) -> Inferred { query_selections(query_selections_text, todo!("translate LambdaExpression at Kotlin line 396")) }

    pub fn query_selections(&self, query_selections_text: String, block: Inferred) {
        self.query_selections = self.SelectionsScope::new(self.query_type.name, query_selections_text, false).todo!("translate CallExpression at Kotlin line 402");
    }

    pub fn resolver_name(&self, name: String) -> Inferred { todo!("translate CallExpression at Kotlin line 405") }

    pub fn fn_(&self, resolve_fn: FieldUnbatchedResolverFn) {
        self.unbatched_resolve_fn = resolve_fn;
    }

    pub fn fn_(&self, resolve_fn: FieldBatchResolverFn) {
        self.batch_resolve_fn = resolve_fn;
    }
}

pub struct MockTenantModuleDSL_FieldScope_CheckerScope {
    pub required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>,
    pub execute_fn: Option<CheckerFn>,
    pub coord: Coordinate,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
    pub field_type: GraphQLOutputType,
}

impl MockTenantModuleDSL_FieldScope_CheckerScope {
    pub fn new() -> Self {
        Self { required_selection_sets: HashMap::new(), execute_fn: None, coord: todo!("derive property at Kotlin line 421"), schema: todo!("derive property at Kotlin line 423"), fac: todo!("derive property at Kotlin line 424"), query_type: todo!("derive property at Kotlin line 425"), object_type: todo!("derive property at Kotlin line 426"), field_type: todo!("derive property at Kotlin line 427") }
    }

    pub fn no_access(&self, msg: String) -> ! { todo!("map exception to Result at Kotlin line 429") }

    pub fn object_selections(&self, selections_name: String, object_selections_text: String) -> Inferred { object_selections(selections_name, object_selections_text, todo!("translate LambdaExpression at Kotlin line 434")) }

    pub fn object_selections(&self, selections_name: String, object_selections_text: String, block: Inferred) -> Inferred { self.required_selection_sets.todo!("translate CallExpression at Kotlin line 440") }

    pub fn query_selections(&self, selections_name: String, query_selections_text: String) -> Inferred { query_selections(selections_name, query_selections_text, todo!("translate LambdaExpression at Kotlin line 447")) }

    pub fn query_selections(&self, selections_name: String, query_selections_text: String, block: Inferred) -> Inferred { self.required_selection_sets.todo!("translate CallExpression at Kotlin line 453") }

    pub fn fn_(&self, execute_fn: CheckerFn) {
        self.execute_fn = execute_fn;
    }
}

pub struct MockTenantModuleDSL_TypeScope {
    pub type_name: String,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
}

impl MockTenantModuleDSL_TypeScope {
    pub fn new(type_name: String) -> Self {
        Self { type_name, schema: todo!("derive property at Kotlin line 465"), fac: todo!("derive property at Kotlin line 467"), query_type: todo!("derive property at Kotlin line 468"), object_type: todo!("derive property at Kotlin line 469") }
    }

    pub fn node_batched_executor(&self, selective: bool, block: NodeBatchResolverFn) {
        node_resolver_executors.todo!("translate CallExpression at Kotlin line 475");
    }

    pub fn node_unbatched_executor(&self, selective: bool, block: NodeUnbatchedResolverFn) {
        node_resolver_executors.todo!("translate CallExpression at Kotlin line 482");
    }

    pub fn checker(&self, block: Inferred) -> Inferred { type_checker_executors.todo!("translate CallExpression at Kotlin line 486") }
}

pub struct MockTenantModuleDSL_TypeScope_SelectionsScope {
    type_name: String,
    pub object_selections_text: String,
    pub for_checker: bool,
    variable_providers: Vec<VariablesResolver>,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub object_type: GraphQLObjectType,
}

impl MockTenantModuleDSL_TypeScope_SelectionsScope {
    pub fn new(type_name: String, object_selections_text: String, for_checker: bool) -> Self {
        Self { type_name, object_selections_text, for_checker, variable_providers: vec![], schema: todo!("derive property at Kotlin line 500"), fac: todo!("derive property at Kotlin line 502"), query_type: todo!("derive property at Kotlin line 503"), object_type: todo!("derive property at Kotlin line 504") }
    }

    pub fn variables(&self, names: String, rss: Option<RequiredSelectionSet>, resolve_fn: VariablesResolverFn) {
        self.variable_providers.add(MockVariablesResolver::new(names, rss, resolve_fn));
    }

    pub fn to_rss(&self) -> Inferred { create_rss(self.type_name, self.object_selections_text, self.variable_providers, self.for_checker) }
}

pub struct MockTenantModuleDSL_TypeScope_CheckerScope {
    pub required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>,
    pub execute_fn: CheckerFn,
    pub schema: EngineSchema,
    pub fac: F,
    pub query_type: GraphQLObjectType,
    pub type_name: String,
    pub object_type: GraphQLObjectType,
}

impl MockTenantModuleDSL_TypeScope_CheckerScope {
    pub fn new() -> Self {
        Self { required_selection_sets: HashMap::new(), execute_fn: todo!("translate LambdaExpression at Kotlin line 520"), schema: todo!("derive property at Kotlin line 522"), fac: todo!("derive property at Kotlin line 524"), query_type: todo!("derive property at Kotlin line 525"), type_name: todo!("derive property at Kotlin line 526"), object_type: todo!("derive property at Kotlin line 527") }
    }

    pub fn object_selections(&self, selections_name: String, object_selections_text: String) -> Inferred { object_selections(selections_name, object_selections_text, todo!("translate LambdaExpression at Kotlin line 532")) }

    pub fn object_selections(&self, selections_name: String, object_selections_text: String, block: Inferred) -> Inferred { self.required_selection_sets.todo!("translate CallExpression at Kotlin line 538") }

    pub fn query_selections(&self, selections_name: String, query_selections_text: String) -> Inferred { query_selections(selections_name, query_selections_text, todo!("translate LambdaExpression at Kotlin line 545")) }

    pub fn query_selections(&self, selections_name: String, query_selections_text: String, block: Inferred) -> Inferred { self.required_selection_sets.todo!("translate CallExpression at Kotlin line 551") }

    pub fn fn_(&self, execute_fn: CheckerFn) {
        self.execute_fn = execute_fn;
    }
}
