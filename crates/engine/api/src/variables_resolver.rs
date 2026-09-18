// Draft only. Source core/engine/api/src/main/kotlin/viaduct/engine/api/VariablesResolver.kt
use std::collections::{HashMap, HashSet};
use vd_shared_graphql::parsed_selections::ParsedSelections;

// Kotlin line 10
pub trait VariablesResolver {
    fn variable_names(&self) -> HashSet<String>;
    fn required_selection_set(&self) -> Option<RequiredSelectionSet> { None }
    async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>>;
    fn validated(&self) -> VariablesResolver { if self == Empty {
        self;
    } else {
        Validated::new(self);
    } }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesResolver_ResolveCtx {
    pub object_data: Sync,
    pub arguments: HashMap<String, Option<KotlinAny>>,
}

impl VariablesResolver_ResolveCtx {
    pub fn new(object_data: Sync, arguments: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { object_data, arguments }
    }
}

pub struct VariablesResolver_Companion {
    pub empty: VariablesResolver,
}

impl VariablesResolver_Companion {
    pub fn new() -> Self {
        Self { empty: todo!("translate ObjectLiteralExpression at Kotlin line 59") }
    }

    pub fn const_(&self, vars: HashMap<String, Option<KotlinAny>>) -> VariablesResolver { if vars.is_empty() {
        self.empty;
    } else {
        Const::new(vars);
    } }

    pub fn from_selection_set_variables(&self, object_selections: Option<ParsedSelections>, query_selections: Option<ParsedSelections>, variables: Vec<SelectionSetVariable>, for_checker: bool, attribution: Option<ExecutionAttribution>) -> Vec<VariablesResolver> { Builder::new(object_selections, query_selections, variables, for_checker, attribution)::build_all() }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesResolver_Companion_Const {
    pub values: HashMap<String, Option<KotlinAny>>,
    pub variable_names: HashSet<String>,
}

impl VariablesResolver_Companion_Const {
    pub fn new(values: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { values, variable_names: values.keys }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> Inferred { self.values }
}

pub struct VariablesResolver_Companion_Builder {
    object_selections: Option<ParsedSelections>,
    query_selections: Option<ParsedSelections>,
    variables: Vec<SelectionSetVariable>,
    for_checker: bool,
    attribution: Option<ExecutionAttribution>,
    variables_by_name: Inferred,
    bindings: HashMap<String, VariablesResolver>,
}

impl VariablesResolver_Companion_Builder {
    pub fn new(object_selections: Option<ParsedSelections>, query_selections: Option<ParsedSelections>, variables: Vec<SelectionSetVariable>, for_checker: bool, attribution: Option<ExecutionAttribution>) -> Self {
        Self { object_selections, query_selections, variables, for_checker, attribution, variables_by_name: variables.todo!("translate CallExpression at Kotlin line 84").todo!("translate CallExpression at Kotlin line 85"), bindings: HashMap::new() }
    }

    pub fn build_all(&self) -> Vec<VariablesResolver> {
        self.variables.todo!("translate CallExpression at Kotlin line 98");
        return self.bindings.values.distinct();
    }

    fn build_one(&self, building: HashSet<String>, v: SelectionSetVariable) -> VariablesResolver {
        let extant = self.bindings[v.name];
        if extant != None { return extant };
        let vr = todo!("translate WhenExpression at Kotlin line 109");
        self.bindings[v.name] = vr;
        return vr;
    }

    fn create_from_argument(&self, v: FromArgumentVariable) -> VariablesResolver {
        let path = v.value_from_path.split(".".to_owned());
        return FromArgument::new(v.name, path);
    }

    fn create_from_field(&self, building: HashSet<String>, v: FromFieldVariable, selections: ParsedSelections) -> VariablesResolver {
        if v.value_from_path.is_blank() {
            todo!("map exception to Result at Kotlin line 138");
        };
        let path = v.value_from_path.split(".".to_owned());
        if path.is_empty() {
            todo!("map exception to Result at Kotlin line 142");
        };
        let view = todo!("translate CallExpression at Kotlin line 145");
        let nested_var_refs = view.selections.collect_variable_references();
        if todo!("translate BinaryExpression at Kotlin line 153") {
            todo!("map exception to Result at Kotlin line 157");
        };
        let nested_variables_resolvers = nested_var_refs.todo!("translate CallExpression at Kotlin line 159");
        let required_selection_set = RequiredSelectionSet::new(view, nested_variables_resolvers, self.for_checker, todo!("translate SafeQualifiedExpression at Kotlin line 172"));
        return FromFieldVariablesResolver::new(v.name, path, required_selection_set);
    }
}

// Kotlin line 197
#[derive(Debug, Clone, PartialEq)]
pub struct Validated {
    pub delegate: VariablesResolver,
}

impl Validated {
    pub fn new(delegate: VariablesResolver) -> Self {
        Self { delegate }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { self.delegate.resolve(ctx, context).todo!("translate CallExpression at Kotlin line 210") }
}

// Kotlin line 231
#[derive(Debug, Clone, PartialEq)]
pub struct FromArgument {
    pub name: String,
    pub path: Vec<String>,
    reader: Inferred,
    pub variable_names: HashSet<String>,
}

impl FromArgument {
    pub fn new(name: String, path: Vec<String>) -> Self {
        Self { name, path, reader: InputValueReader::new(path), variable_names: set_of(name) }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 253")) }
}

// Kotlin line 256
#[derive(Debug, Clone, PartialEq)]
pub struct FromFieldVariablesResolver {
    pub name: String,
    pub path: Vec<String>,
    pub required_selection_set: RequiredSelectionSet,
    reader: Inferred,
    pub variable_names: HashSet<String>,
}

impl FromFieldVariablesResolver {
    pub fn new(name: String, path: Vec<String>, required_selection_set: RequiredSelectionSet) -> Self {
        Self { name, path, required_selection_set, reader: EngineDataReader::new(path), variable_names: set_of(name) }
    }

    pub async fn resolve(&self, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 282")) }
}

// Kotlin line 285
pub fn variable_names() -> HashSet<String> { todo!("property initialization at Kotlin line 285") }

// Kotlin line 290
pub async fn resolve(receiver: Vec<VariablesResolver>, ctx: ResolveCtx, context: EngineExecutionContext) -> HashMap<String, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 294") }

// Kotlin line 296
pub fn check_disjoint(receiver: Vec<VariablesResolver>) {
    todo!("translate CallExpression at Kotlin line 298");
}

// Kotlin line 308
pub struct VariableCycleException {
    pub var_name: String,
    pub selections: ParsedSelections,
    pub message: String,
}

impl VariableCycleException {
    pub fn new(var_name: String, selections: ParsedSelections) -> Self {
        Self { var_name, selections, message: todo!("derive property at Kotlin line 317") }
    }
}
