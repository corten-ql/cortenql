// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/testing/ResolverTestDslDocument.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 18
pub struct ResolverTestDslDocument {
    pub schema_sdl: String,
    pub field_definitions: Vec<DslFieldResolver>,
    pub node_definitions: Vec<DslNodeResolver>,
    pub checker_definitions: Vec<DslChecker>,
}

impl ResolverTestDslDocument {
    pub fn new(schema_sdl: String, field_definitions: Vec<DslFieldResolver>, node_definitions: Vec<DslNodeResolver>, checker_definitions: Vec<DslChecker>) -> Self {
        Self { schema_sdl, field_definitions, node_definitions, checker_definitions }
    }
}

pub struct ResolverTestDslDocument_Companion {

}

impl ResolverTestDslDocument_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn parse(&self, source: String, include_built_in_schema: bool) -> ResolverTestDslDocument {
        let document = Parser::parse(source);
        let fields = vec![];
        let nodes = vec![];
        let checkers = vec![];
        document.definitions.todo!("translate CallExpression at Kotlin line 34");
        todo!("translate CallExpression at Kotlin line 57");
        todo!("translate CallExpression at Kotlin line 60");
        todo!("translate CallExpression at Kotlin line 63");
        let stripped = document.todo!("translate CallExpression at Kotlin line 68");
        return ResolverTestDslDocument::new((if include_built_in_schema { BUILT_IN_SCHEMA + "\n".to_owned() } else { "".to_owned() }) + AstPrinter::print_ast(stripped), fields, nodes, checkers);
    }

    fn collect_object_definition(&self, type_name: String, directives: Vec<Directive>, field_definitions: Vec<FieldDefinition>, fields: Vec<DslFieldResolver>, nodes: Vec<DslNodeResolver>, checkers: Vec<DslChecker>) {
        collect_checkers(type_name, None, directives, checkers);
        directives.todo!("translate CallExpression at Kotlin line 89").todo!("translate CallExpression at Kotlin line 90");
        field_definitions.todo!("translate CallExpression at Kotlin line 99");
    }

    fn is_selective(&self) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 154").unwrap_or_else(|| true) }

    fn collect_checkers(&self, type_name: String, field_name: Option<String>, directives: Vec<Directive>, checkers: Vec<DslChecker>) {
        directives.todo!("translate CallExpression at Kotlin line 165").todo!("translate CallExpression at Kotlin line 165");
    }

    fn parse_path_variables(&self, value: GraphQLValue<KotlinAny>) -> Vec<DslPathVariable> {
        let values = todo!("translate WhenExpression at Kotlin line 205");
        return values.todo!("translate CallExpression at Kotlin line 213").todo!("translate CallExpression at Kotlin line 242");
    }

    fn parse_variables_provider(&self, value: GraphQLValue<KotlinAny>) -> DslVariablesProvider {
        todo!("translate CallExpression at Kotlin line 250");
        let fields = value.unique_fields(VARS_ARGUMENT);
        todo!("translate CallExpression at Kotlin line 252");
        let names = fields.get_value("names".to_owned());
        todo!("translate CallExpression at Kotlin line 254");
        let parsed_names = names.values.todo!("translate CallExpression at Kotlin line 255");
        todo!("translate CallExpression at Kotlin line 259");
        let script = fields.get_value(SCRIPT_ARGUMENT);
        todo!("translate CallExpression at Kotlin line 261");
        return DslVariablesProvider::new(parsed_names.to_set(), script.required_value());
    }

    fn parse_variables(&self, value: GraphQLValue<KotlinAny>) -> Vec<DslVariable> {
        let values = todo!("translate WhenExpression at Kotlin line 266");
        return values.todo!("translate CallExpression at Kotlin line 271").todo!("translate CallExpression at Kotlin line 296");
    }

    fn strip_dsl_directives(&self, definition: Definition<KotlinAny>) -> Definition<KotlinAny> { todo!("translate WhenExpression at Kotlin line 304") }

    fn without_dsl_directives(&self) -> FieldDefinition { todo!("translate CallExpression at Kotlin line 324") }

    fn without_dsl_directives(&self) -> Vec<Directive> { todo!("translate CallExpression at Kotlin line 326") }

    fn require_only_arguments(&self, directive: Directive, allowed: HashSet<String>) {
        todo!("translate CallExpression at Kotlin line 332");
        let unexpected = directive.arguments.todo!("translate CallExpression at Kotlin line 335").filter_not(todo!("translate CallableReferenceExpression at Kotlin line 335"));
        todo!("translate CallExpression at Kotlin line 336");
    }

    fn required_argument(&self, name: String) -> GraphQLValue<KotlinAny> { argument(name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 345")) }

    fn argument(&self, name: String) -> Option<GraphQLValue<KotlinAny>> { todo!("translate SafeQualifiedExpression at Kotlin line 349") }

    fn parse_id(&self, value: GraphQLValue<KotlinAny>) -> String { todo!("translate WhenExpression at Kotlin line 352") }
}

// Kotlin line 360
#[derive(Debug, Clone, PartialEq)]
pub struct DslFieldResolver {
    pub type_name: String,
    pub field_name: String,
    pub of: String,
    pub qf: String,
    pub path_variables: Vec<DslPathVariable>,
    pub variables: Vec<DslVariable>,
    pub variables_provider: Option<DslVariablesProvider>,
    pub script: String,
    pub is_selective: bool,
}

impl DslFieldResolver {
    pub fn new(type_name: String, field_name: String, of: String, qf: String, path_variables: Vec<DslPathVariable>, variables: Vec<DslVariable>, variables_provider: Option<DslVariablesProvider>, script: String, is_selective: bool) -> Self {
        Self { type_name, field_name, of, qf, path_variables, variables, variables_provider, script, is_selective }
    }
}

// Kotlin line 372
#[derive(Debug, Clone, PartialEq)]
pub struct DslChecker {
    pub type_name: String,
    pub field_name: Option<String>,
    pub inputs: Vec<DslCheckerInput>,
    pub script: String,
}

impl DslChecker {
    pub fn new(type_name: String, field_name: Option<String>, inputs: Vec<DslCheckerInput>, script: String) -> Self {
        Self { type_name, field_name, inputs, script }
    }
}

// Kotlin line 379
#[derive(Debug, Clone, PartialEq)]
pub struct DslCheckerInput {
    pub name: String,
    pub of: String,
    pub qf: String,
    pub variables: Vec<DslVariable>,
    pub variables_provider: Option<DslVariablesProvider>,
}

impl DslCheckerInput {
    pub fn new(name: String, of: String, qf: String, variables: Vec<DslVariable>, variables_provider: Option<DslVariablesProvider>) -> Self {
        Self { name, of, qf, variables, variables_provider }
    }
}

// Kotlin line 387
#[derive(Debug, Clone, PartialEq)]
pub struct DslVariablesProvider {
    pub names: HashSet<String>,
    pub script: String,
}

impl DslVariablesProvider {
    pub fn new(names: HashSet<String>, script: String) -> Self {
        Self { names, script }
    }
}

// Kotlin line 392
#[derive(Debug, Clone, PartialEq)]
pub struct DslPathVariable {
    pub name: String,
    pub path: Vec<String>,
}

impl DslPathVariable {
    pub fn new(name: String, path: Vec<String>) -> Self {
        Self { name, path }
    }
}

// Kotlin line 397
#[derive(Debug, Clone, PartialEq)]
pub struct DslVariable {
    pub name: String,
    pub source: DslVariableSource,
    pub path: Vec<String>,
}

impl DslVariable {
    pub fn new(name: String, source: DslVariableSource, path: Vec<String>) -> Self {
        Self { name, source, path }
    }
}

// Kotlin line 403
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DslVariableSource {
    ARGUMENT,
    OBJECT,
    QUERY
}

// Kotlin line 409
#[derive(Debug, Clone, PartialEq)]
pub struct DslNodeResolver {
    pub type_name: String,
    pub ids: Vec<String>,
    pub script: String,
    pub is_selective: bool,
}

impl DslNodeResolver {
    pub fn new(type_name: String, ids: Vec<String>, script: String, is_selective: bool) -> Self {
        Self { type_name, ids, script, is_selective }
    }
}

// Kotlin line 416
fn required_value(receiver: StringValue) -> String { todo!("translate CallExpression at Kotlin line 416") }

// Kotlin line 418
fn unique_fields(receiver: ObjectValue, context: String) -> HashMap<String, GraphQLValue<KotlinAny>> {
    todo!("translate CallExpression at Kotlin line 419");
    return object_fields.todo!("translate CallExpression at Kotlin line 422");
}

// Kotlin line 425
pub const RESOLVER_DIRECTIVE: &'static str = "resolver";

// Kotlin line 426
pub const NODE_RESOLVER_DIRECTIVE: &'static str = "nodeResolver";

// Kotlin line 427
pub const CHECKER_DIRECTIVE: &'static str = "checker";

// Kotlin line 428
pub const INPUTS_ARGUMENT: &'static str = "inputs";

// Kotlin line 429
pub const SCRIPT_ARGUMENT: &'static str = "script";

// Kotlin line 430
pub const IS_SELECTIVE_ARGUMENT: &'static str = "isSelective";

// Kotlin line 431
pub const OF_ARGUMENT: &'static str = "of";

// Kotlin line 432
pub const QF_ARGUMENT: &'static str = "qf";

// Kotlin line 433
pub const PATH_VARS_ARGUMENT: &'static str = "pathVars";

// Kotlin line 434
pub const VARIABLES_ARGUMENT: &'static str = "variables";

// Kotlin line 435
pub const VARS_ARGUMENT: &'static str = "vars";

// Kotlin line 436
pub const NAME_FIELD: &'static str = "name";

// Kotlin line 437
pub const PATH_FIELD: &'static str = "path";

// Kotlin line 438
pub const ID_FIELD: &'static str = "id";

// Kotlin line 439
pub const IDS_ARGUMENT: &'static str = "ids";

// Kotlin line 440
pub fn graphql_name() -> Inferred { Regex::new("[_A-Za-z][_0-9A-Za-z]*".to_owned()) }

// Kotlin line 442
pub fn built_in_schema() -> String { todo!("translate StringTemplateExpression at Kotlin line 443").trim_indent() }
