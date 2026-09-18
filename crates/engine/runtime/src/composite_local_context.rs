// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/context/CompositeLocalContext.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct CompositeLocalContext {
    contexts: HashMap<KClass<KotlinAny>, KotlinAny>,
}

impl CompositeLocalContext {
    pub fn new(contexts: HashMap<KClass<KotlinAny>, KotlinAny>) -> Self {
        Self { contexts }
    }

    pub fn get<T>(&self) -> Inferred { get(todo!("translate ClassLiteralExpression at Kotlin line 26")) }

    pub fn get<T>(&self, ctx_klass: KClass<T>) -> Option<T> {
        todo!("translate AnnotatedExpression at Kotlin line 29");
    }

    pub fn add_or_update(&self, new_context: KotlinAny) -> CompositeLocalContext {
        let new_ctxs = self.contexts.to_mutable_map();
        new_context.todo!("translate CallExpression at Kotlin line 35");
        return with_contexts(new_ctxs);
    }
}

pub struct CompositeLocalContext_Companion {
    pub empty: CompositeLocalContext,
}

impl CompositeLocalContext_Companion {
    pub fn new() -> Self {
        Self { empty: CompositeLocalContext::new() }
    }

    pub fn with_contexts(&self, ctxs: KotlinAny) -> Inferred { with_contexts(ctxs.to_set()) }

    pub fn with_contexts(&self, ctxs: HashSet<KotlinAny>) -> Inferred { with_contexts(ctxs.todo!("translate CallExpression at Kotlin line 45")) }

    fn with_contexts(&self, ctxs: HashMap<KClass<KotlinAny>, KotlinAny>) -> Inferred { CompositeLocalContext::new(ctxs) }
}

// Kotlin line 51
pub fn find<T>(container: KotlinAny, ctx: Option<KotlinAny>, ctx_klass: KClass<T>) -> T {
    if ctx == None { todo!("map exception to Result at Kotlin line 57") };
    let composite_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 58").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 59"));
    let result = composite_context.get(ctx_klass).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 61"));
    return ctx_klass.safe_cast(result).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 63"));
}

// Kotlin line 66
pub const IS_ENGINE2: &'static str = "viaduct.engine.runtime.isEngine2";

// Kotlin line 69
pub fn is_engine2() -> bool { todo!("property initialization at Kotlin line 69") }

// Kotlin line 72
pub fn set_is_engine2(receiver: ExecutionInput) {
    graph_ql_context.put(IS_ENGINE2, true);
}

// Kotlin line 76
pub const IS_INTROSPECTIVE: &'static str = "viaduct.service.runtime.isIntrospective";

// Kotlin line 78
pub fn is_introspective() -> bool { todo!("property initialization at Kotlin line 78") }

// Kotlin line 81
pub fn set_is_introspective(receiver: ExecutionInput, is_introspective: bool) {
    graph_ql_context.put(IS_INTROSPECTIVE, is_introspective);
}

// Kotlin line 85
pub const SKIP_QUERY_PLAN_CACHE: &'static str = "viaduct.engine.runtime.skipQueryPlanCache";

// Kotlin line 87
pub fn skip_query_plan_cache() -> bool { todo!("property initialization at Kotlin line 87") }

// Kotlin line 90
pub fn set_skip_query_plan_cache(receiver: ExecutionInput, skip_query_plan_cache: bool) {
    graph_ql_context.put(SKIP_QUERY_PLAN_CACHE, skip_query_plan_cache);
}

// Kotlin line 94
pub fn update_composite_local_context<T>(receiver: ExecutionContext, updater: Box<dyn Fn(Option<T>) -> T>) -> CompositeLocalContext {
    let composite_context = get_local_context().unwrap_or_else(|| todo!("map exception to Result at Kotlin line 97"));
    let current_ctx = composite_context.get();
    let updated_ctx = updater(current_ctx);
    return composite_context.add_or_update(updated_ctx);
}

// Kotlin line 105
pub fn get_local_context_for_type<T>(receiver: ExecutionContext) -> Option<T> {
    let composite_context = get_local_context().unwrap_or_else(|| return None);
    return composite_context.get();
}

// Kotlin line 112
pub fn find_local_context_for_type<T>(receiver: ExecutionContext) -> T { find(self, get_local_context(), todo!("translate ClassLiteralExpression at Kotlin line 112")) }

// Kotlin line 114
pub fn has_local_context_of_type<T>(receiver: ExecutionContext) -> bool { get_local_context_for_type() != None }

// Kotlin line 118
pub fn update_composite_local_context<T>(receiver: ExecutionInput, updater: Box<dyn Fn(Option<T>) -> T>) -> CompositeLocalContext {
    let composite_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 119").unwrap_or_else(|| CompositeLocalContext::empty);
    let current_ctx = composite_context.get();
    let updated_ctx = updater(current_ctx);
    return composite_context.add_or_update(updated_ctx);
}

// Kotlin line 125
pub fn get_local_context_for_type<T>(receiver: ExecutionInput) -> Option<T> {
    let composite_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 127").unwrap_or_else(|| return None);
    return composite_context.get();
}

// Kotlin line 132
pub fn find_local_context_for_type<T>(receiver: ExecutionInput) -> T { find(self, local_context, todo!("translate ClassLiteralExpression at Kotlin line 132")) }

// Kotlin line 134
pub fn has_local_context_of_type<T>(receiver: ExecutionInput) -> bool { get_local_context_for_type() != None }

// Kotlin line 138
pub fn get_local_context_for_type<T>(receiver: DataFetchingEnvironment) -> Option<T> {
    let composite_context = get_local_context().unwrap_or_else(|| return None);
    return composite_context.get();
}

// Kotlin line 145
pub fn find_local_context_for_type<T>(receiver: DataFetchingEnvironment) -> T { find(self, get_local_context(), todo!("translate ClassLiteralExpression at Kotlin line 145")) }

// Kotlin line 147
pub fn has_local_context_of_type<T>(receiver: DataFetchingEnvironment) -> bool { get_local_context_for_type() != None }

// Kotlin line 151
pub fn update_composite_local_context<T>(receiver: ExecutionStrategyParameters, updater: Box<dyn Fn(Option<T>) -> T>) -> CompositeLocalContext {
    let composite_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 152").unwrap_or_else(|| CompositeLocalContext::empty);
    let current_ctx = composite_context.get();
    let updated_ctx = updater(current_ctx);
    return composite_context.add_or_update(updated_ctx);
}

// Kotlin line 158
pub fn get_local_context_for_type<T>(receiver: ExecutionStrategyParameters) -> Option<T> {
    let composite_context = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 160").unwrap_or_else(|| return None);
    return composite_context.get();
}

// Kotlin line 165
pub fn has_local_context_of_type<T>(receiver: ExecutionStrategyParameters) -> bool { get_local_context_for_type() != None }
