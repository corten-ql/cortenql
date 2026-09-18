// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/ViaductDescriptor.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::root_field_reference::RootFieldReference;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::field_resolver_executor::FieldResolverExecutor;
use vd_engine_api::node_resolver_executor::NodeResolverExecutor;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_service_api::schema_id::SchemaId;
use vd_service_api::viaduct::Viaduct;
use vd_service_runtime::standard_viaduct::StandardViaduct;

// Kotlin line 23
pub struct ViaductDescriptor {
    schemas: Vec<SchemaDescriptor>,
    field_resolvers: Vec<FieldResolverDescriptor>,
    node_resolvers: Vec<NodeResolverDescriptor>,
    checkers: Vec<CheckerDescriptor>,
}

impl ViaductDescriptor {
    pub fn new(schemas: Vec<SchemaDescriptor>, field_resolvers: Vec<FieldResolverDescriptor>, node_resolvers: Vec<NodeResolverDescriptor>, checkers: Vec<CheckerDescriptor>) -> Self {
        Self { schemas, field_resolvers, node_resolvers, checkers }
    }

    pub fn to_string(&self) -> String { todo!("translate CallExpression at Kotlin line 121").trim_end() }

    fn section<T>(&self, title: String, values: Vec<T>, render: Inferred) {
        line();
        line(format!("{}:", title));
        if values.is_empty() {
            line("  <none>".to_owned());
        } else {
            values.todo!("translate CallExpression at Kotlin line 172");
        };
    }

    fn block(&self, indent: String, text: String) {
        text.line_sequence().todo!("translate CallExpression at Kotlin line 181").todo!("translate CallExpression at Kotlin line 182");
    }

    fn line(&self, text: String) {
        append(text).append('\n');
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_SchemaDescriptor {
    pub schema_id: String,
    pub sdl: String,
}

impl ViaductDescriptor_SchemaDescriptor {
    pub fn new(schema_id: String, sdl: String) -> Self {
        Self { schema_id, sdl }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_FieldResolverDescriptor {
    pub coordinate: Coordinate,
    pub resolver_id: String,
    pub class_name: String,
    pub is_batching: bool,
    pub is_selective: bool,
    pub object_selection_set: Option<RequiredSelectionSetDescriptor>,
    pub query_selection_set: Option<RequiredSelectionSetDescriptor>,
    pub calls: Option<Vec<FieldResolverCallDescriptor>>,
}

impl ViaductDescriptor_FieldResolverDescriptor {
    pub fn new(coordinate: Coordinate, resolver_id: String, class_name: String, is_batching: bool, is_selective: bool, object_selection_set: Option<RequiredSelectionSetDescriptor>, query_selection_set: Option<RequiredSelectionSetDescriptor>, calls: Option<Vec<FieldResolverCallDescriptor>>) -> Self {
        Self { coordinate, resolver_id, class_name, is_batching, is_selective, object_selection_set, query_selection_set, calls }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_FieldResolverCallDescriptor {
    pub index: i32,
    pub arguments: String,
    pub selections: Option<String>,
    pub result: CallResultDescriptor,
    pub time: String,
}

impl ViaductDescriptor_FieldResolverCallDescriptor {
    pub fn new(index: i32, arguments: String, selections: Option<String>, result: CallResultDescriptor, time: String) -> Self {
        Self { index, arguments, selections, result, time }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_VariablesResolverCallDescriptor {
    pub index: i32,
    pub arguments: String,
    pub object_data: String,
    pub result: CallResultDescriptor,
    pub time: String,
}

impl ViaductDescriptor_VariablesResolverCallDescriptor {
    pub fn new(index: i32, arguments: String, object_data: String, result: CallResultDescriptor, time: String) -> Self {
        Self { index, arguments, object_data, result, time }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_CheckerCallDescriptor {
    pub index: i32,
    pub checker_type: CheckerType,
    pub arguments: String,
    pub object_data_map: String,
    pub result: CallResultDescriptor,
    pub time: String,
}

impl ViaductDescriptor_CheckerCallDescriptor {
    pub fn new(index: i32, checker_type: CheckerType, arguments: String, object_data_map: String, result: CallResultDescriptor, time: String) -> Self {
        Self { index, checker_type, arguments, object_data_map, result, time }
    }
}

pub struct ViaductDescriptor_CallResultDescriptor {

}

impl ViaductDescriptor_CallResultDescriptor {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_CallResultDescriptor_Success {
    pub value: String,
}

impl ViaductDescriptor_CallResultDescriptor_Success {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_CallResultDescriptor_Failure {
    pub class_name: String,
    pub message: Option<String>,
}

impl ViaductDescriptor_CallResultDescriptor_Failure {
    pub fn new(class_name: String, message: Option<String>) -> Self {
        Self { class_name, message }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_NodeResolverDescriptor {
    pub type_name: String,
    pub class_name: String,
    pub is_batching: bool,
    pub is_selective: bool,
}

impl ViaductDescriptor_NodeResolverDescriptor {
    pub fn new(type_name: String, class_name: String, is_batching: bool, is_selective: bool) -> Self {
        Self { type_name, class_name, is_batching, is_selective }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_CheckerDescriptor {
    pub coordinate: String,
    pub class_name: String,
    pub required_selection_sets: Vec<NamedRequiredSelectionSetDescriptor>,
    pub calls: Option<Vec<CheckerCallDescriptor>>,
}

impl ViaductDescriptor_CheckerDescriptor {
    pub fn new(coordinate: String, class_name: String, required_selection_sets: Vec<NamedRequiredSelectionSetDescriptor>, calls: Option<Vec<CheckerCallDescriptor>>) -> Self {
        Self { coordinate, class_name, required_selection_sets, calls }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_NamedRequiredSelectionSetDescriptor {
    pub name: String,
    pub required_selection_set: Option<RequiredSelectionSetDescriptor>,
}

impl ViaductDescriptor_NamedRequiredSelectionSetDescriptor {
    pub fn new(name: String, required_selection_set: Option<RequiredSelectionSetDescriptor>) -> Self {
        Self { name, required_selection_set }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_RequiredSelectionSetDescriptor {
    pub type_name: String,
    pub for_checker: bool,
    pub selections: String,
    pub variables_resolvers: Vec<VariablesResolverDescriptor>,
    pub already_described: bool,
}

impl ViaductDescriptor_RequiredSelectionSetDescriptor {
    pub fn new(type_name: String, for_checker: bool, selections: String, variables_resolvers: Vec<VariablesResolverDescriptor>, already_described: bool) -> Self {
        Self { type_name, for_checker, selections, variables_resolvers, already_described }
    }

    pub fn to_string(&self) -> String { render_required_selection_set_descriptor() }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductDescriptor_VariablesResolverDescriptor {
    pub variable_names: HashSet<String>,
    pub class_name: String,
    pub required_selection_set: Option<RequiredSelectionSetDescriptor>,
    pub calls: Option<Vec<VariablesResolverCallDescriptor>>,
}

impl ViaductDescriptor_VariablesResolverDescriptor {
    pub fn new(variable_names: HashSet<String>, class_name: String, required_selection_set: Option<RequiredSelectionSetDescriptor>, calls: Option<Vec<VariablesResolverCallDescriptor>>) -> Self {
        Self { variable_names, class_name, required_selection_set, calls }
    }

    pub fn to_string(&self) -> String { render_variables_resolver_descriptor() }
}

pub struct ViaductDescriptor_Companion {
    schema_printer: Inferred,
    describe: NodeResolverDescriptor,
}

impl ViaductDescriptor_Companion {
    pub fn new() -> Self {
        Self { schema_printer: SchemaPrinter::new(), describe: todo!("derive property at Kotlin line 258") }
    }

    pub fn from(&self, viaduct: Viaduct) -> ViaductDescriptor { check_not_null(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 192")).descriptor() }

    pub fn from(&self, required_selection_set: RequiredSelectionSet) -> RequiredSelectionSetDescriptor { describe_required_selection_set(required_selection_set, HashSet::new()) }

    pub fn from(&self, variables_resolver: VariablesResolver) -> VariablesResolverDescriptor { describe_variables_resolver(variables_resolver, HashSet::new()) }

    pub fn from_generated(&self, viaduct: Viaduct, config: GeneratedViaductDescriptorConfig) -> ViaductDescriptor { ViaductDescriptor::new(todo!("translate SafeQualifiedExpression at Kotlin line 203").unwrap_or_else(|| vec![SchemaDescriptor::new(SchemaId::base::to_string(), self.schema_printer.print(config.schema.schema))]), config.field_resolver_executors.todo!("translate CallExpression at Kotlin line 206").todo!("translate CallExpression at Kotlin line 207"), config.node_resolver_executors.todo!("translate CallExpression at Kotlin line 209").todo!("translate CallExpression at Kotlin line 210"), (config.field_checker_executors.todo!("translate CallExpression at Kotlin line 212") + config.type_checker_executors.todo!("translate CallExpression at Kotlin line 213")).todo!("translate CallExpression at Kotlin line 215").todo!("translate CallExpression at Kotlin line 216")) }

    fn schema_descriptors(&self) -> Vec<SchemaDescriptor> { engine_registry.get_registered_schema_ids().todo!("translate CallExpression at Kotlin line 221").todo!("translate CallExpression at Kotlin line 222") }

    fn describe(&self, coord: Coordinate, instrumented_field_resolver_factory: Option<Instrumented>) -> FieldResolverDescriptor { FieldResolverDescriptor::new(coord, resolver_id, debug_class_name(), is_batching, is_selective, todo!("translate SafeQualifiedExpression at Kotlin line 239"), todo!("translate SafeQualifiedExpression at Kotlin line 240"), todo!("translate SafeQualifiedExpression at Kotlin line 241")) }

    fn describe_calls(&self) -> Vec<FieldResolverCallDescriptor> { recorder.log.todo!("translate CallExpression at Kotlin line 245") }

    fn describe(&self, coordinate: String) -> CheckerDescriptor { CheckerDescriptor::new(coordinate, debug_class_name(), required_selection_sets.to_sorted_map().todo!("translate CallExpression at Kotlin line 273"), todo!("translate SafeQualifiedExpression at Kotlin line 276")) }

    fn describe_calls(&self) -> Vec<CheckerCallDescriptor> { recorder.log.todo!("translate CallExpression at Kotlin line 280") }

    fn describe_with_fresh_context(&self) -> RequiredSelectionSetDescriptor { describe_required_selection_set(self, HashSet::new()) }

    fn describe_required_selection_set(&self, rss: RequiredSelectionSet, seen: HashSet<Id>) -> RequiredSelectionSetDescriptor {
        let already_descriptored = !seen.add(rss.id);
        return RequiredSelectionSetDescriptor::new(rss.selections.type_name, rss.for_checker, rss.selections.describe(), if already_descriptored {
            vec![];
        } else {
            rss.variables_resolvers.todo!("translate CallExpression at Kotlin line 308");
        }, already_descriptored);
    }

    fn describe_variables_resolver(&self, variables_resolver: VariablesResolver, seen: HashSet<Id>) -> VariablesResolverDescriptor { VariablesResolverDescriptor::new(variables_resolver.variable_names, variables_resolver.debug_class_name(), todo!("translate SafeQualifiedExpression at Kotlin line 321"), todo!("translate SafeQualifiedExpression at Kotlin line 324")) }

    fn describe_calls(&self) -> Vec<VariablesResolverCallDescriptor> { recorder.log.todo!("translate CallExpression at Kotlin line 329") }

    fn as_string(&self) -> String { format!("{}.{}", first, second) }
}

// Kotlin line 346
pub fn describe(receiver: RequiredSelectionSet) -> RequiredSelectionSetDescriptor { ViaductDescriptor::from(self) }

// Kotlin line 348
pub fn describe(receiver: VariablesResolver) -> VariablesResolverDescriptor { ViaductDescriptor::from(self) }

// Kotlin line 350
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedViaductDescriptorConfig {
    pub schema: EngineSchema,
    pub field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>,
    pub instrumented_field_resolver_factory: Option<Instrumented>,
    pub node_resolver_executors: Vec<(String, NodeResolverExecutor)>,
    pub field_checker_executors: HashMap<Coordinate, CheckerExecutor>,
    pub type_checker_executors: HashMap<String, CheckerExecutor>,
}

impl GeneratedViaductDescriptorConfig {
    pub fn new(schema: EngineSchema, field_resolver_executors: Vec<(Coordinate, FieldResolverExecutor)>, instrumented_field_resolver_factory: Option<Instrumented>, node_resolver_executors: Vec<(String, NodeResolverExecutor)>, field_checker_executors: HashMap<Coordinate, CheckerExecutor>, type_checker_executors: HashMap<String, CheckerExecutor>) -> Self {
        Self { schema, field_resolver_executors, instrumented_field_resolver_factory, node_resolver_executors, field_checker_executors, type_checker_executors }
    }
}

// Kotlin line 359
pub struct DescribedViaduct {
    pub delegate: Viaduct,
    pub descriptor: Box<dyn Fn() -> ViaductDescriptor>,
}

impl DescribedViaduct {
    pub fn new(delegate: Viaduct, descriptor: Box<dyn Fn() -> ViaductDescriptor>) -> Self {
        Self { delegate, descriptor }
    }
}

// Kotlin line 364
fn resolver_or_null(receiver: Instrumented, coord: Coordinate) -> Option<Instrumented> { resolvers[coord] }

// Kotlin line 366
fn debug_class_name(receiver: KotlinAny) -> String { todo!("translate ClassLiteralExpression at Kotlin line 366").qualified_name.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 366").java.name) }

// Kotlin line 368
fn render_required_selection_set_descriptor(receiver: RequiredSelectionSetDescriptor) -> String { todo!("translate CallExpression at Kotlin line 369").trim_end() }

// Kotlin line 373
fn render_variables_resolver_descriptor(receiver: VariablesResolverDescriptor) -> String { todo!("translate CallExpression at Kotlin line 374").trim_end() }

// Kotlin line 378
fn append_required_selection_set_descriptor(receiver: StringBuilder, label: String, rss: Option<RequiredSelectionSetDescriptor>) {
    if rss == None {
        line(format!("{}: <none>", label));
        return;
    };
    line(format!("{}:", label));
    append_required_selection_set_descriptor(rss, label.leading_whitespace() + "  ".to_owned());
}

// Kotlin line 391
fn append_required_selection_set_descriptor(receiver: StringBuilder, rss: RequiredSelectionSetDescriptor, indent: String) {
    line(todo!("translate StringTemplateExpression at Kotlin line 395"));
    line(todo!("translate StringTemplateExpression at Kotlin line 396"));
    if rss.already_described {
        line(format!("{}selections: <already described>", indent));
        return;
    };
    line(format!("{}selections:", indent));
    block(format!("{}  ", indent), rss.selections);
    if rss.variables_resolvers.is_empty() {
        line(format!("{}variablesResolvers: <none>", indent));
    } else {
        line(format!("{}variablesResolvers:", indent));
        rss.variables_resolvers.todo!("translate CallExpression at Kotlin line 408");
    };
}

// Kotlin line 414
fn append_field_resolver_calls(receiver: StringBuilder, calls: Option<Vec<FieldResolverCallDescriptor>>) {
    if calls == None {
        return;
    };
    if calls.is_empty() {
        line("      calls: <none>".to_owned());
        return;
    };
    line("      calls:".to_owned());
    calls.todo!("translate CallExpression at Kotlin line 425");
}

// Kotlin line 442
fn append_checker_calls(receiver: StringBuilder, calls: Option<Vec<CheckerCallDescriptor>>) {
    if calls == None {
        return;
    };
    if calls.is_empty() {
        line("      calls: <none>".to_owned());
        return;
    };
    line("      calls:".to_owned());
    calls.todo!("translate CallExpression at Kotlin line 453");
}

// Kotlin line 467
fn append_variables_resolver_descriptor(receiver: StringBuilder, resolver: VariablesResolverDescriptor, indent: String) {
    line(todo!("translate StringTemplateExpression at Kotlin line 471"));
    line(todo!("translate StringTemplateExpression at Kotlin line 472"));
    append_required_selection_set_descriptor(format!("{}  requiredSelectionSet", indent), resolver.required_selection_set);
    append_variables_resolver_calls(resolver.calls, format!("{}  ", indent));
}

// Kotlin line 477
fn append_variables_resolver_calls(receiver: StringBuilder, calls: Option<Vec<VariablesResolverCallDescriptor>>, indent: String) {
    if calls == None {
        return;
    };
    if calls.is_empty() {
        line(format!("{}calls: <none>", indent));
        return;
    };
    line(format!("{}calls:", indent));
    calls.todo!("translate CallExpression at Kotlin line 491");
}

// Kotlin line 504
fn append_call_result(receiver: StringBuilder, result: CallResultDescriptor, indent: String) {
    todo!("translate WhenExpression at Kotlin line 508");
}

// Kotlin line 521
fn describe(receiver: ParsedSelections) -> String { todo!("translate CallExpression at Kotlin line 522").trim_end() }

// Kotlin line 536
fn describe_value(value: Option<KotlinAny>) -> String { describe_value(value, Collections::new_set_from_map(IdentityHashMap::new())) }

// Kotlin line 542
fn describe_value(value: Option<KotlinAny>, seen: HashSet<i32>) -> String { todo!("translate WhenExpression at Kotlin line 546") }

// Kotlin line 559
fn describe_root_field_reference(value: RootFieldReference, seen: HashSet<i32>) -> String { todo!("translate CallExpression at Kotlin line 563") }

// Kotlin line 571
fn describe_map(value: HashMap<KotlinAny, KotlinAny>, seen: HashSet<i32>) -> String {
    if value.is_empty() {
        return "{}".to_owned();
    };
    return todo!("translate CallExpression at Kotlin line 579");
}

// Kotlin line 590
fn describe_iterable(value: Vec<KotlinAny>, seen: HashSet<i32>) -> String {
    let values = value.to_list();
    if values.is_empty() {
        return "[]".to_owned();
    };
    return todo!("translate CallExpression at Kotlin line 599");
}

// Kotlin line 608
fn describe_engine_object_data(value: Sync, seen: HashSet<i32>) -> String {
    let identity = System::identity_hash_code(value);
    if !seen.add(identity) {
        return todo!("translate StringTemplateExpression at Kotlin line 614");
    };
    return todo!("translate TryExpression at Kotlin line 617");
}

// Kotlin line 640
fn describe_checker_result(result: CheckerResult) -> String { todo!("translate WhenExpression at Kotlin line 641") }

// Kotlin line 651
fn describe_failure(receiver: KotlinError) -> Failure { ViaductDescriptor::call_result_descriptor::Failure::new(debug_class_name(), message) }

// Kotlin line 657
fn append_dump_entry(receiver: StringBuilder, prefix: String, value: String) {
    let lines = value.lines();
    append(prefix).append_line(lines.first());
    lines.drop(1).todo!("translate CallExpression at Kotlin line 663");
}

// Kotlin line 668
fn escape_for_dump(receiver: String) -> String { todo!("translate CallExpression at Kotlin line 669") }

// Kotlin line 682
fn leading_whitespace(receiver: String) -> String { todo!("translate CallExpression at Kotlin line 682") }

// Kotlin line 684
fn block(receiver: StringBuilder, indent: String, text: String) {
    text.line_sequence().todo!("translate CallExpression at Kotlin line 689").todo!("translate CallExpression at Kotlin line 690");
}

// Kotlin line 693
fn line(receiver: StringBuilder, text: String) {
    append(text).append('\n');
}
