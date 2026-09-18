// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/CheckerVariablesExtraction.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::variables_resolver::FromArgument;
use vd_engine_api::variables_resolver::FromFieldVariablesResolver;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::variables_resolver::Validated;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::variable_definitions::VariableFromArgumentDefinitions;
use vd_engine_api::variable_definitions::VariableFromFieldDefinitions;
use vd_engine_api::variable_definitions::VariableFromFunctionDefinitions;

// Kotlin line 17
pub fn extract_checker_variable_definitions(required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>, object_type_name: Option<String>, query_type_name: Option<String>, checker_type: Option<CheckerType>) -> HashMap<String, ResolverVariableDefinitions> { required_selection_sets.todo!("translate CallExpression at Kotlin line 24") }

// Kotlin line 35
pub const DEFAULT_QUERY_TYPE_NAME: &'static str = "Query";

// Kotlin line 37
pub fn retain_checker_variables(receiver: VariableFromFunctionDefinitions, retained_names: HashSet<String>) -> Option<VariableFromFunctionDefinitions> { todo!("translate WhenExpression at Kotlin line 40") }

// Kotlin line 45
pub struct CheckerVariableDefinitionsBuilder {
    input_name: String,
    object_type_name: String,
    query_type_name: String,
    checker_type: Option<CheckerType>,
    definitions: Inferred,
    providers: Inferred,
}

impl CheckerVariableDefinitionsBuilder {
    pub fn new(input_name: String, object_type_name: String, query_type_name: String, checker_type: Option<CheckerType>) -> Self {
        Self { input_name, object_type_name, query_type_name, checker_type, definitions: linked_map_of(), providers: vec![] }
    }

    pub fn build(&self, required_selection_set: RequiredSelectionSet) -> ResolverVariableDefinitions {
        add(required_selection_set);
        return ResolverVariableDefinitions::new(VariableFromArgumentDefinitions::new(self.definitions.todo!("translate CallExpression at Kotlin line 80").to_map()), VariableFromFieldDefinitions::new(self.definitions.todo!("translate CallExpression at Kotlin line 86").to_map()), VariableFromFieldDefinitions::new(self.definitions.todo!("translate CallExpression at Kotlin line 92").to_map()), todo!("translate SafeQualifiedExpression at Kotlin line 97"));
    }

    fn add(&self, required_selection_set: RequiredSelectionSet) {
        require_supported_root(required_selection_set);
        let referenced_names = required_selection_set.selections.collect_variable_references();
        required_selection_set.variables_resolvers.todo!("translate CallExpression at Kotlin line 110").todo!("translate CallExpression at Kotlin line 111");
    }

    fn add_variable(&self, resolver: VariablesResolver, selected_names: HashSet<String>) {
        todo!("translate WhenExpression at Kotlin line 120");
    }

    fn add_from_argument(&self, resolver: FromArgument) {
        todo!("translate CallExpression at Kotlin line 128");
        declare(resolver.name, Definition::FromArgument::new(resolver.path.join_to_string(".".to_owned())));
    }

    fn add_from_field(&self, resolver: FromFieldVariablesResolver) {
        let required_selection_set = resolver.required_selection_set;
        add(required_selection_set);
        let path = resolver.path.join_to_string(".".to_owned());
        let definition = todo!("translate WhenExpression at Kotlin line 139");
        declare(resolver.name, definition);
    }

    fn add_from_function(&self, resolver: VariablesResolver, canonical: VariablesResolver, selected_names: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 156");
        todo!("translate CallExpression at Kotlin line 160");
        selected_names.todo!("translate CallExpression at Kotlin line 163");
        let existing = self.providers.todo!("translate CallExpression at Kotlin line 164");
        if existing != None {
            existing.selected_names = existing.selected_names + selected_names;
            return;
        };
        let overlapping = self.providers.todo!("translate CallExpression at Kotlin line 169").to_set().intersect(selected_names);
        todo!("translate CallExpression at Kotlin line 170");
        self.providers += Provider::new(resolver, selected_names);
    }

    fn declare(&self, name: String, definition: Definition) {
        let existing = self.definitions[name];
        todo!("translate CallExpression at Kotlin line 181");
        self.definitions[name] = definition;
    }

    fn require_supported_root(&self, required_selection_set: RequiredSelectionSet) {
        let root = required_selection_set.selections.type_name;
        todo!("translate CallExpression at Kotlin line 189");
    }
}

pub trait CheckerVariableDefinitionsBuilder_Definition {

}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerVariableDefinitionsBuilder_Definition_FromArgument {
    pub path: String,
}

impl CheckerVariableDefinitionsBuilder_Definition_FromArgument {
    pub fn new(path: String) -> Self {
        Self { path }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerVariableDefinitionsBuilder_Definition_FromObjectField {
    pub path: String,
}

impl CheckerVariableDefinitionsBuilder_Definition_FromObjectField {
    pub fn new(path: String) -> Self {
        Self { path }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerVariableDefinitionsBuilder_Definition_FromQueryField {
    pub path: String,
}

impl CheckerVariableDefinitionsBuilder_Definition_FromQueryField {
    pub fn new(path: String) -> Self {
        Self { path }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckerVariableDefinitionsBuilder_Definition_FromFunction {

}

impl CheckerVariableDefinitionsBuilder_Definition_FromFunction {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct CheckerVariableDefinitionsBuilder_Provider {
    pub resolver: VariablesResolver,
    pub selected_names: HashSet<String>,
}

impl CheckerVariableDefinitionsBuilder_Provider {
    pub fn new(resolver: VariablesResolver, selected_names: HashSet<String>) -> Self {
        Self { resolver, selected_names }
    }
}

// Kotlin line 195
pub struct CheckerVariablesProviderDefinitions {
    input_name: String,
    providers: Vec<(VariablesResolver, HashSet<String>)>,
    pub variable_names: HashSet<String>,
}

impl CheckerVariablesProviderDefinitions {
    pub fn new(input_name: String, providers: Vec<(VariablesResolver, HashSet<String>)>) -> Self {
        Self { input_name, providers, variable_names: providers.todo!("translate CallExpression at Kotlin line 199") }
    }

    pub fn retaining_variables(&self, retained_names: HashSet<String>) -> Option<VariableFromFunctionDefinitions> {
        let retained_providers = self.providers.todo!("translate CallExpression at Kotlin line 202");
        return todo!("translate SafeQualifiedExpression at Kotlin line 205");
    }

    pub async fn provide_variables(&self, object_data: Sync, arguments: HashMap<String, Option<KotlinAny>>, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 213") }
}

// Kotlin line 229
fn unwrap_validation(receiver: VariablesResolver) -> VariablesResolver { todo!("translate WhenExpression at Kotlin line 230") }
