// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/CollectSubfields.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 10
pub trait CollectSubfields {
    fn invoke(&self, schema: EngineSchema, object_type: GraphQLObjectType, fields: Vec<FieldDetails>, variables: CoercedVariables, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> Result;
}

pub struct CollectSubfields_Companion {
    pub default: CollectSubfields,
}

impl CollectSubfields_Companion {
    pub fn new() -> Self {
        Self { default: default(CollectFields::default) }
    }

    pub fn default(&self, collect_fields: CollectFields) -> CollectSubfields { DefaultCollectSubfields::new(collect_fields) }

    pub fn cached(&self, underlying: CollectSubfields) -> CollectSubfields { CachedCollectSubfields::new(underlying) }
}

// Kotlin line 59
pub struct DefaultCollectSubfields {
    collect_fields: CollectFields,
}

impl DefaultCollectSubfields {
    pub fn new(collect_fields: CollectFields) -> Self {
        Self { collect_fields }
    }

    pub fn invoke(&self, schema: EngineSchema, object_type: GraphQLObjectType, fields: Vec<FieldDetails>, variables: CoercedVariables, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> Result {
        let collected_fields_map = linked_map_of();
        let new_defer_usages = vec![];
        let mut enabled_defer: Option<Directive> = None;
        todo!("translate ForExpression at Kotlin line 72");
        return CollectFields::Result::new(collected_fields_map.todo!("translate CallExpression at Kotlin line 98"), new_defer_usages, enabled_defer);
    }
}

// Kotlin line 107
pub struct CachedCollectSubfields {
    underlying: CollectSubfields,
    results: Inferred,
}

impl CachedCollectSubfields {
    pub fn new(underlying: CollectSubfields) -> Self {
        Self { underlying, results: ConcurrentHashMap::new() }
    }

    pub fn invoke(&self, schema: EngineSchema, object_type: GraphQLObjectType, fields: Vec<FieldDetails>, variables: CoercedVariables, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> Result {
        let key = Key::new(schema, object_type, fields, variables, fragments, field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled);
        return self.results.todo!("translate CallExpression at Kotlin line 128");
    }
}

pub struct CachedCollectSubfields_Key {
    pub schema: EngineSchema,
    pub object_type: GraphQLObjectType,
    pub fields: Vec<FieldDetails>,
    pub variables: CoercedVariables,
    pub fragments: Fragments,
    pub field_rss_origin_filtering_kill_switch_enabled: bool,
    pub incremental_execution_enabled: bool,
}

impl CachedCollectSubfields_Key {
    pub fn new(schema: EngineSchema, object_type: GraphQLObjectType, fields: Vec<FieldDetails>, variables: CoercedVariables, fragments: Fragments, field_rss_origin_filtering_kill_switch_enabled: bool, incremental_execution_enabled: bool) -> Self {
        Self { schema, object_type, fields, variables, fragments, field_rss_origin_filtering_kill_switch_enabled, incremental_execution_enabled }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate IsExpression at Kotlin line 152") && todo!("translate BinaryExpression at Kotlin line 153") && todo!("translate BinaryExpression at Kotlin line 154") && todo!("translate BinaryExpression at Kotlin line 155") && todo!("translate BinaryExpression at Kotlin line 156") && todo!("translate BinaryExpression at Kotlin line 157") && self.field_rss_origin_filtering_kill_switch_enabled == other.field_rss_origin_filtering_kill_switch_enabled && self.incremental_execution_enabled == other.incremental_execution_enabled }

    pub fn hash_code(&self) -> i32 {
        let mut hash = System::identity_hash_code(self.schema);
        hash = 31 * hash + System::identity_hash_code(self.object_type);
        hash = 31 * hash + System::identity_hash_code(self.fields);
        hash = 31 * hash + System::identity_hash_code(self.variables);
        hash = 31 * hash + System::identity_hash_code(self.fragments);
        hash = 31 * hash + self.field_rss_origin_filtering_kill_switch_enabled.hash_code();
        return 31 * hash + self.incremental_execution_enabled.hash_code();
    }
}
