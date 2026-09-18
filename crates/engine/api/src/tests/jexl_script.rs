// Draft only. Source core/engine/api/src/testFixtures/kotlin/viaduct/engine/api/testing/JEXLScript.kt
use std::collections::{HashMap, HashSet};
use crate::checker_result::CheckerResult;
use crate::checker_result_context::CheckerResultContext;
use crate::engine_object_data::EngineObjectData;

// Kotlin line 25
pub fn jexl_dispatcher() -> Inferred { Dispatchers::io::limited_parallelism(Int::max_value) }

// Kotlin line 27
pub struct JEXLError {

}

impl JEXLError {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 29
pub fn prepare_jexl_script(coordinate: String, source: String, script_bindings: HashMap<String, Option<KotlinAny>>) -> JexlScript {
    let reserved = set_of("query".to_owned(), "mutation".to_owned(), "objectValue".to_owned(), "queryValue".to_owned(), "error".to_owned(), "ref".to_owned(), "id".to_owned(), "inputs".to_owned(), "allow".to_owned(), "deny".to_owned(), "denyWithMessage".to_owned());
    todo!("translate CallExpression at Kotlin line 35");
    let binding_types = script_bindings.values.filter_not_null().todo!("translate CallExpression at Kotlin line 36").distinct();
    let engine = JexlBuilder::new()::features(JexlFeatures::new()::lexical(true)::lexical_shade(true)::new_instance(false)::side_effect_global(false)::pragma(false)::annotation(false))::permissions(JexlPermissions::ClassPermissions::new(todo!("translate ClassLiteralExpression at Kotlin line 48").java, todo!("translate ClassLiteralExpression at Kotlin line 48").java, todo!("translate ClassLiteralExpression at Kotlin line 48").java, binding_types.to_typed_array())::compose("viaduct.engine.api.testing { +JEXLObjectValue { get(); } }".to_owned(), "java.lang { Object { getClass(); } }".to_owned()))::sandbox(JexlSandbox::new()::todo!("translate CallExpression at Kotlin line 54"))::strict(true)::silent(false)::safe(false)::cancellable(true)::create();
    return engine.create_script(engine.create_info(coordinate, 1, 1), source);
}

// Kotlin line 71
pub fn require_jexl_argument_names(argument_names: Vec<String>, coordinate: String, script_bindings: HashMap<String, Option<KotlinAny>>) {
    todo!("translate CallExpression at Kotlin line 76");
    todo!("translate CallExpression at Kotlin line 79");
}

// Kotlin line 82
pub fn create_jexl_script_bindings(argument_names: Vec<String>, arguments: HashMap<String, Option<KotlinAny>>, script_bindings: HashMap<String, Option<KotlinAny>>) -> MapContext { MapContext::new(HashMap::new(script_bindings))::todo!("translate CallExpression at Kotlin line 87") }

// Kotlin line 92
pub async fn evaluate_jexl(receiver: JexlScript, bindings: MapContext) -> Option<KotlinAny> { todo!("translate CallExpression at Kotlin line 92") }

// Kotlin line 94
pub async fn evaluate_jexl<T>(receiver: JexlScript, bindings: MapContext, convert_output: Box<dyn Fn(Option<KotlinAny>) -> T>) -> T { todo!("translate TryExpression at Kotlin line 98") }

// Kotlin line 115
pub fn script_input(value: Option<KotlinAny>, path: String) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 119") }

// Kotlin line 137
pub fn script_integer(value: KotlinAny, path: String) -> i32 {
    let integer = todo!("translate WhenExpression at Kotlin line 141");
    todo!("translate CallExpression at Kotlin line 147");
    return integer.to_int();
}

// Kotlin line 153
pub struct PreparedJEXLVariablesProvider {
    coordinate: String,
    argument_names: Vec<String>,
    pub names: HashSet<String>,
    pub source: String,
    script_bindings: HashMap<String, Option<KotlinAny>>,
    expected_names: Inferred,
    script: JexlScript,
}

impl PreparedJEXLVariablesProvider {
    pub fn new(coordinate: String, argument_names: Vec<String>, names: HashSet<String>, source: String, script_bindings: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { coordinate, argument_names, names, source, script_bindings, expected_names: names.to_set(), script: todo!("derive property at Kotlin line 161") }
    }

    pub async fn evaluate(&self, arguments: HashMap<String, Option<KotlinAny>>) -> HashMap<String, Option<KotlinAny>> {
        let output = self.script.evaluate_jexl(create_jexl_script_bindings(self.argument_names, arguments, self.script_bindings));
        todo!("translate CallExpression at Kotlin line 171");
        todo!("translate CallExpression at Kotlin line 172");
        todo!("translate CallExpression at Kotlin line 173");
        return self.expected_names.todo!("translate CallExpression at Kotlin line 176");
    }
}

// Kotlin line 180
pub struct PreparedJEXLChecker {
    coordinate: String,
    pub source: String,
    argument_names: Vec<String>,
    script_bindings: HashMap<String, Option<KotlinAny>>,
    script: Inferred,
    deny_with_message: Inferred,
}

impl PreparedJEXLChecker {
    pub fn new(coordinate: String, source: String, argument_names: Vec<String>, script_bindings: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { coordinate, source, argument_names, script_bindings, script: prepare_jexl_script(coordinate, source, script_bindings), deny_with_message: JEXLCheckerDenialCallable::new() }
    }

    pub fn bindings(&self, arguments: HashMap<String, Option<KotlinAny>>, inputs: HashMap<String, HashMap<String, Sync>>) -> MapContext { create_jexl_script_bindings(self.argument_names, arguments, self.script_bindings).todo!("translate CallExpression at Kotlin line 200") }

    pub async fn evaluate(&self, bindings: MapContext) -> CheckerResult {
        let result = self.script.evaluate_jexl(bindings);
        todo!("translate CallExpression at Kotlin line 209");
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 210");
    }
}

// Kotlin line 214
pub struct JEXLCheckerDenial {
    pub message: String,
    pub error: Inferred,
}

impl JEXLCheckerDenial {
    pub fn new(message: String) -> Self {
        Self { message, error: IllegalStateException::new(message) }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool { true }

    pub fn combine(&self, field_result: Error) -> Error { self }
}

// Kotlin line 222
pub struct JEXLCheckerDenialCallable {

}

impl JEXLCheckerDenialCallable {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn call(&self, message: Option<KotlinAny>) -> Error {
        todo!("translate CallExpression at Kotlin line 224");
        return JEXLCheckerDenial::new(message);
    }
}

// Kotlin line 229
pub const JEXL_FROM_RSS: &'static str = "**FROM_RSS**";

// Kotlin line 231
pub fn jexl_object_value(value: Sync, from_rss: bool) -> HashMap<String, Option<KotlinAny>> { JEXLObjectValue::new(value, from_rss) }

// Kotlin line 236
pub fn unwrap_jexl_object_value(value: Option<KotlinAny>) -> Option<Sync> { todo!("translate SafeQualifiedExpression at Kotlin line 236") }

// Kotlin line 238
pub struct JEXLObjectValue {
    pub value: Sync,
    from_rss: bool,
    pub entries: HashSet<Entry<String, Option<KotlinAny>>>,
}

impl JEXLObjectValue {
    pub fn new(value: Sync, from_rss: bool) -> Self {
        Self { value, from_rss, entries: todo!("derive property at Kotlin line 242") }
    }

    pub fn contains_key(&self, key: String) -> bool { (self.from_rss && key == JEXL_FROM_RSS) || todo!("translate BinaryExpression at Kotlin line 248") }

    pub fn get(&self, key: String) -> Option<KotlinAny> { if self.from_rss && key == JEXL_FROM_RSS {
        true;
    } else {
        let input = todo!("translate TryExpression at Kotlin line 254");
        script_value(input, self.from_rss);
    } }
}

// Kotlin line 264
pub struct JEXLInputReadException {
    pub cause: KotlinError,
}

impl JEXLInputReadException {
    pub fn new(cause: KotlinError) -> Self {
        Self { cause }
    }
}

// Kotlin line 266
pub fn script_value(value: Option<KotlinAny>, from_rss: bool) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 270") }

// Kotlin line 277
pub fn require_jexl_resolver_output(value: Option<KotlinAny>, path: String) {
    todo!("translate WhenExpression at Kotlin line 281");
}

// Kotlin line 291
pub struct JEXLExecutionCallable {
    bridge_context: CoroutineContext,
    mutation: bool,
    execute: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> Sync>,
}

impl JEXLExecutionCallable {
    pub fn new(bridge_context: CoroutineContext, mutation: bool, execute: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> Sync>) -> Self {
        Self { bridge_context, mutation, execute }
    }

    pub fn call(&self, selections: String) -> HashMap<String, Option<KotlinAny>> { call(selections, HashMap::new()) }

    pub fn call(&self, selections: String, variables: HashMap<KotlinAny, KotlinAny>) -> HashMap<String, Option<KotlinAny>> {
        let operation = if self.mutation { "mutation".to_owned() } else { "query".to_owned() };
        let bindings = variables.entries.todo!("translate CallExpression at Kotlin line 303");
        return JEXLObjectValue::new(todo!("translate CallExpression at Kotlin line 307"));
    }
}

// Kotlin line 311
pub struct JEXLReferenceCallable {
    create_reference: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> KotlinAny>,
}

impl JEXLReferenceCallable {
    pub fn new(create_reference: Box<dyn Fn(String, HashMap<String, Option<KotlinAny>>) -> KotlinAny>) -> Self {
        Self { create_reference }
    }

    pub fn call(&self, path: String) -> KotlinAny { call(path, HashMap::new()) }

    pub fn call(&self, path: String, arguments: HashMap<String, Option<KotlinAny>>) -> KotlinAny {
        todo!("translate CallExpression at Kotlin line 320");
        let values = arguments.todo!("translate CallExpression at Kotlin line 321");
        return create_reference(path, values);
    }
}
