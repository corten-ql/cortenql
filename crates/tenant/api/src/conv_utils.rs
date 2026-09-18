// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ConvUtils.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::coordinate::gj;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::conv_memo::ConvMemo;

// Kotlin line 17
pub fn memoize_if<From, To>(receiver: ConvMemo, memo_key: String, predicate: bool, fn_: Box<dyn Fn() -> Conv<From, To>>) -> Conv<From, To> { if predicate {
    build_if_absent(memo_key, fn_);
} else {
    fn_();
} }

// Kotlin line 32
pub fn supports_selections() -> bool { todo!("property initialization at Kotlin line 32") }

// Kotlin line 36
pub fn mappable_fields() -> Vec<GraphQLFieldDefinition> { todo!("property initialization at Kotlin line 36") }

// Kotlin line 49
pub fn mappable_fields_cache() -> Inferred { ConcurrentHashMap::new() }

// Kotlin line 52
pub fn create_selection_convs<From, To>(schema: EngineSchema, type_: GraphQLObjectType, selection_set: Option<EngineSelectionSet>, build_field_conv: Box<dyn Fn(GraphQLType, Option<EngineSelectionSet>) -> Conv<From, To>>) -> HashMap<String, Conv<From, To>> { if selection_set != None {
    selection_set.selections().todo!("translate CallExpression at Kotlin line 68");
} else {
    type_.mappable_fields.todo!("translate CallExpression at Kotlin line 79");
} }
