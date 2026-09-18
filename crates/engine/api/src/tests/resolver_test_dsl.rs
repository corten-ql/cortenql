// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/testing/executors/ResolverTestDsl.kt
use std::collections::{HashMap, HashSet};
use crate::checker_metadata::CheckerMetadata;
use crate::engine_execution_context::EngineExecutionContext;
use crate::engine_object_data::EngineObjectData;
use crate::engine_schema::EngineSchema;
use crate::engine_selection_set::EngineSelectionSet;
use crate::variables_resolver::FromArgument;
use crate::variables_resolver::FromFieldVariablesResolver;
use crate::node_reference::NodeReference;
use crate::required_selection_set::RequiredSelectionSet;
use crate::resolve_selection_set_options::ResolveSelectionSetOptions;
use crate::resolved_engine_object_data::ResolvedEngineObjectData;
use crate::root_field_reference::RootFieldReference;
use crate::variables_resolver::VariablesResolver;
use crate::tests::engine_test_module::EngineTestModule;
use crate::tests::mocks::MockFieldUnbatchedResolverExecutor;
use crate::tests::mocks::MockNodeUnbatchedResolverExecutor;
use crate::tests::mock_tenant_module_dsl::MockTenantModuleDSL;
use crate::tests::mocks::MockVariablesResolver;
use crate::tests::mocks::create_schema_with_wiring;
use crate::selections_parser::SelectionsParser;
use crate::checker_executor::CheckerExecutor;
use crate::variable_definitions::VariableFromArgumentDefinitions;
use crate::variable_definitions::VariableFromFieldDefinitions;
use crate::variable_definitions::VariableFromFunctionDefinitions;
use crate::tests::resolver_test_dsl_document::DslChecker;
use crate::tests::resolver_test_dsl_document::DslVariable;
use crate::tests::resolver_test_dsl_document::DslVariableSource;
use crate::tests::resolver_test_dsl_document::DslVariablesProvider;
use crate::tests::jexl_script::JEXLError;
use crate::tests::jexl_script::JEXLExecutionCallable;
use crate::tests::jexl_script::JEXLReferenceCallable;
use crate::tests::jexl_script::PreparedJEXLChecker;
use crate::tests::jexl_script::PreparedJEXLVariablesProvider;
use crate::tests::resolver_test_dsl_document::ResolverTestDslDocument;
use crate::tests::jexl_script::create_jexl_script_bindings;
use crate::tests::jexl_script::jexl_dispatcher;
use crate::tests::jexl_script::jexl_object_value;
use crate::tests::jexl_script::prepare_jexl_script;
use crate::tests::jexl_script::require_jexl_argument_names;
use crate::tests::jexl_script::require_jexl_resolver_output;
use crate::tests::jexl_script::script_integer;
use crate::tests::jexl_script::unwrap_jexl_object_value;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_shared_graphql::selections_parser_utils::SelectionsParserUtils;

// Kotlin line 66
pub fn from_dsl(receiver: Companion, schema_sdl: String, script_bindings: HashMap<String, Option<KotlinAny>>, block: Inferred) -> EngineTestModule {
    let scripted = scripted_engine_test_module(schema_sdl, script_bindings);
    let native = EngineTestModule::new(scripted.full_schema, block);
    let fields = scripted.field_resolver_executors.to_list() + native.field_resolver_executors;
    let nodes = scripted.node_resolver_executors.to_list() + native.node_resolver_executors;
    todo!("translate CallExpression at Kotlin line 75");
    todo!("translate CallExpression at Kotlin line 76");
    todo!("translate CallExpression at Kotlin line 77");
    todo!("translate CallExpression at Kotlin line 78");
    return EngineTestModule::new(scripted.full_schema, fields, nodes, scripted.checker_executors + native.checker_executors, scripted.type_checker_executors + native.type_checker_executors);
}

// Kotlin line 88
fn scripted_engine_test_module(source: String, script_bindings: HashMap<String, Option<KotlinAny>>) -> EngineTestModule {
    let document = ResolverTestDslDocument::parse(source, false);
    let schema = create_schema_with_wiring(document.schema_sdl, true);
    let nodes_by_id = document.node_definitions.todo!("translate CallExpression at Kotlin line 94");
    todo!("translate CallExpression at Kotlin line 95");
    let node_types = nodes_by_id.to_map();
    let fields = document.field_definitions.todo!("translate CallExpression at Kotlin line 97");
    let nodes = document.node_definitions.todo!("translate CallExpression at Kotlin line 138");
    todo!("translate NamedFunction at Kotlin line 160");
    return EngineTestModule::new(schema, fields, nodes, document.checker_definitions.todo!("translate CallExpression at Kotlin line 211").todo!("translate CallExpression at Kotlin line 211"), document.checker_definitions.todo!("translate CallExpression at Kotlin line 212").todo!("translate CallExpression at Kotlin line 212"));
}

// Kotlin line 216
pub struct ScriptVariables {
    coordinate: String,
    pub type_name: String,
    pub argument_names: Vec<String>,
    pub of: String,
    pub qf: String,
    pub definitions: Vec<DslVariable>,
    pub provider: Option<DslVariablesProvider>,
    pub script_bindings: HashMap<String, Option<KotlinAny>>,
    for_checker: bool,
    object_selections: Inferred,
    query_selections: Inferred,
    used: Inferred,
    declarations: Inferred,
    resolvers: Inferred,
    pub function_provider: Option<VariableFromFunctionDefinitions>,
    pub object_rss: Inferred,
    pub query_rss: Inferred,
}

impl ScriptVariables {
    pub fn new(coordinate: String, type_name: String, argument_names: Vec<String>, of: String, qf: String, definitions: Vec<DslVariable>, provider: Option<DslVariablesProvider>, script_bindings: HashMap<String, Option<KotlinAny>>, for_checker: bool) -> Self {
        Self { coordinate, type_name, argument_names, of, qf, definitions, provider, script_bindings, for_checker, object_selections: todo!("translate SafeQualifiedExpression at Kotlin line 227"), query_selections: todo!("translate SafeQualifiedExpression at Kotlin line 228"), used: (todo!("translate SafeQualifiedExpression at Kotlin line 229").or_empty() + todo!("translate SafeQualifiedExpression at Kotlin line 229").or_empty()).to_set(), declarations: definitions.associate_by(todo!("translate CallableReferenceExpression at Kotlin line 230")).to_mutable_map(), resolvers: HashMap::new(), function_provider: todo!("translate SafeQualifiedExpression at Kotlin line 232"), object_rss: rss(self.object_selections), query_rss: rss(self.query_selections) }
    }

    pub fn paths(&self, source: DslVariableSource) -> HashMap<String, String> { self.declarations.values.todo!("translate CallExpression at Kotlin line 264").todo!("translate CallExpression at Kotlin line 264") }

    fn resolver(&self, name: String, building: HashSet<String>) -> VariablesResolver {
        todo!("translate CallExpression at Kotlin line 270");
        todo!("translate SafeQualifiedExpression at Kotlin line 271");
        let declaration = todo!("translate CallExpression at Kotlin line 272");
        let result = todo!("translate WhenExpression at Kotlin line 273");
        self.resolvers[name] = result;
        return result;
    }

    fn rss(&self, selections: Option<ParsedSelections>) -> Option<RequiredSelectionSet> { todo!("translate SafeQualifiedExpression at Kotlin line 287") }
}

// Kotlin line 295
pub struct ScriptInvocation {
    schema: EngineSchema,
    context: EngineExecutionContext,
    node_types: HashMap<String, String>,
}

impl ScriptInvocation {
    pub fn new(schema: EngineSchema, context: EngineExecutionContext, node_types: HashMap<String, String>) -> Self {
        Self { schema, context, node_types }
    }

    pub async fn bind_execution(&self, bindings: MapContext) {
        let bridge = current_coroutine_context().minus_key(ContinuationInterceptor);
        todo!("translate ForExpression at Kotlin line 302");
        bindings.set("ref".to_owned(), todo!("translate CallExpression at Kotlin line 318"));
    }

    pub fn convert(&self, type_: GraphQLOutputType, value: Option<KotlinAny>, path: String) -> Option<KotlinAny> {
        todo!("translate CallExpression at Kotlin line 340");
        if value == None || todo!("translate IsExpression at Kotlin line 341") || todo!("translate IsExpression at Kotlin line 341") { return value };
        if todo!("translate IsExpression at Kotlin line 342") { return convert(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 342"), value, path) };
        if todo!("translate IsExpression at Kotlin line 343") {
            let list = todo!("translate WhenExpression at Kotlin line 344");
            return list.todo!("translate CallExpression at Kotlin line 354");
        };
        if todo!("translate IsExpression at Kotlin line 356") {
            todo!("translate CallExpression at Kotlin line 357");
            let original = unwrap_jexl_object_value(value);
            todo!("translate SafeQualifiedExpression at Kotlin line 359");
            let typename = todo!("translate SafeQualifiedExpression at Kotlin line 362").unwrap_or_else(|| value["__typename".to_owned()]).unwrap_or_else(|| todo!("translate SafeQualifiedExpression at Kotlin line 362"));
            let concrete = todo!("translate CallExpression at Kotlin line 363");
            todo!("translate CallExpression at Kotlin line 364");
            let builder = ResolvedEngineObjectData::Builder::new(concrete);
            value.todo!("translate CallExpression at Kotlin line 366");
            return builder.build();
        };
        return todo!("translate WhenExpression at Kotlin line 376");
    }
}

// Kotlin line 406
fn project_to(receiver: Option<KotlinAny>, demand: Option<EngineSelectionSet>) -> Option<KotlinAny> {
    if demand == None { return self };
    return todo!("translate WhenExpression at Kotlin line 408");
}

// Kotlin line 421
pub struct QueryScriptObjectData {
    value: Sync,
    pub selections: EngineSelectionSet,
    pub selections: Inferred,
}

impl QueryScriptObjectData {
    pub fn new(value: Sync, selections: EngineSelectionSet) -> Self {
        Self { value, selections, selections: selections.selection_set_for_type(value.type_.name) }
    }

    pub fn get(&self, selection: String) -> Option<KotlinAny> {
        let item = self.value.get(selection);
        if self.selections.traversable_selections().todo!("translate CallExpression at Kotlin line 429") { return item };
        let nested = self.selections.selection_set_for_selection(type_.name, selection);
        todo!("translate NamedFunction at Kotlin line 432");
        return wrap(item);
    }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> { if is_present(selection) { get(selection) } else { None } }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { get_or_null(selection) }
}
