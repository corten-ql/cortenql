// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/SchemaConfiguration.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_shared_graphql::scoped_schema_builder::SchemaScopingMode;
use vd_shared_graphql::scoped_schema_builder::SchemaView;
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 14
pub struct SchemaConfiguration {
    pub initial_full_schema_config: Option<FullSchemaConfig>,
    pub initial_scoped_schemas: HashMap<SchemaId, ScopedSchemaConfig>,
    pub full_schema_config: Option<FullSchemaConfig>,
    pub scoped_schemas: Inferred,
}

impl SchemaConfiguration {
    pub fn new(initial_full_schema_config: Option<FullSchemaConfig>, initial_scoped_schemas: HashMap<SchemaId, ScopedSchemaConfig>) -> Self {
        Self { initial_full_schema_config, initial_scoped_schemas, full_schema_config: initial_full_schema_config, scoped_schemas: ConcurrentHashMap::new(initial_scoped_schemas) }
    }

    pub fn register_schema(&self, schema_id: SchemaId, scoped_schema_compute_block: Box<dyn Fn() -> EngineSchema>, lazy: bool) {
        todo!("translate WhenExpression at Kotlin line 294");
    }
}

pub trait SchemaConfiguration_ScopeConfig {

}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaConfiguration_ScopeConfig_Base {

}

impl SchemaConfiguration_ScopeConfig_Base {
    pub fn new() -> Self {
        Self {  }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchemaConfiguration_ScopeConfig_Scoped {
    pub id: String,
    pub scope_ids: HashSet<String>,
}

impl SchemaConfiguration_ScopeConfig_Scoped {
    pub fn new(id: String, scope_ids: HashSet<String>) -> Self {
        Self { id, scope_ids }
    }
}

pub trait SchemaConfiguration_FullSchemaConfig {
    fn build(&self, schema_factory: SchemaFactory) -> FullSchema;
}

pub struct SchemaConfiguration_FullSchemaConfig_FromSdl {
    sdl: String,
}

impl SchemaConfiguration_FullSchemaConfig_FromSdl {
    pub fn new(sdl: String) -> Self {
        Self { sdl }
    }

    pub fn build(&self, schema_factory: SchemaFactory) -> FullSchema {
        return FullSchema::new(schema_factory.from_sdl(self.sdl));
    }
}

pub struct SchemaConfiguration_FullSchemaConfig_FromResources {
    grt_package_prefix: Option<String>,
    files_included: Option<Regex>,
}

impl SchemaConfiguration_FullSchemaConfig_FromResources {
    pub fn new(grt_package_prefix: Option<String>, files_included: Option<Regex>) -> Self {
        Self { grt_package_prefix, files_included }
    }

    pub fn build(&self, schema_factory: SchemaFactory) -> FullSchema {
        return FullSchema::new(schema_factory.from_resources(self.grt_package_prefix, self.files_included));
    }
}

pub struct SchemaConfiguration_FullSchemaConfig_FromSchema {
    schema: FullSchema,
}

impl SchemaConfiguration_FullSchemaConfig_FromSchema {
    pub fn new(schema: FullSchema) -> Self {
        Self { schema }
    }

    pub fn build(&self, schema_factory: SchemaFactory) -> FullSchema {
        return self.schema;
    }
}

pub trait SchemaConfiguration_ScopedSchemaConfig {
    fn schema_id(&self) -> SchemaId;
    fn lazy(&self) -> bool;
    fn build(&self, full_schema: FullSchema) -> EngineSchema;
}

pub struct SchemaConfiguration_ScopedSchemaConfig_Derived {
    scope_config: ScopeConfig,
    pub lazy: bool,
    declared_scopes: Lazy<HashSet<String>>,
    pub schema_id: SchemaId,
}

impl SchemaConfiguration_ScopedSchemaConfig_Derived {
    pub fn new(scope_config: ScopeConfig, lazy: bool, declared_scopes: Lazy<HashSet<String>>) -> Self {
        Self { scope_config, lazy, declared_scopes, schema_id: scope_config.schema_id() }
    }

    pub fn build(&self, full_schema: FullSchema) -> EngineSchema {
        let scoped_schema = ScopedSchemaBuilder::new(full_schema.schema, vec![], scoping_mode(full_schema, self.declared_scopes.value))::build(self.scope_config.schema_view())::filtered;
        return if todo!("translate BinaryExpression at Kotlin line 126") {
            full_schema;
        } else {
            full_schema.copy(scoped_schema);
        };
    }
}

pub struct SchemaConfiguration_Companion {
    pub default: SchemaConfiguration,
}

impl SchemaConfiguration_Companion {
    pub fn new() -> Self {
        Self { default: from_resources() }
    }

    pub fn from_sdl(&self, sdl: String, scopes: HashSet<ScopeConfig>, lazy_scoped_schemas: bool) -> SchemaConfiguration {
        return SchemaConfiguration::new(FullSchemaConfig::FromSdl::new(sdl), scopes.todo!("translate CallExpression at Kotlin line 162"));
    }

    pub fn from_resources(&self, grt_package_prefix: Option<String>, resources_included: Option<Regex>, scopes: HashSet<ScopeConfig>, lazy_scoped_schemas: bool) -> SchemaConfiguration {
        let declared_scopes = if scopes.todo!("translate CallExpression at Kotlin line 194") {
            declared_scopes_from_resources();
        } else {
            lazy_of(HashSet::new());
        };
        return SchemaConfiguration::new(FullSchemaConfig::FromResources::new(grt_package_prefix, resources_included), scopes.todo!("translate CallExpression at Kotlin line 201"));
    }

    pub fn from_schema(&self, schema: EngineSchema, scopes: HashSet<ScopeConfig>, lazy_scoped_schemas: bool) -> SchemaConfiguration {
        return SchemaConfiguration::new(FullSchemaConfig::FromSchema::new(if todo!("translate IsExpression at Kotlin line 228") { schema } else { FullSchema::new(schema) }), scopes.todo!("translate CallExpression at Kotlin line 229"));
    }

    pub fn declared_scopes_from_resources(&self) -> Lazy<HashSet<String>> {
        let class_loader = Thread::current_thread()::context_class_loader.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 242").java.class_loader);
        return todo!("translate CallExpression at Kotlin line 243");
    }
}

pub struct SchemaConfiguration_FromPrebuiltFullSchema {
    compute_block: Box<dyn Fn() -> EngineSchema>,
}

impl SchemaConfiguration_FromPrebuiltFullSchema {
    pub fn new(compute_block: Box<dyn Fn() -> EngineSchema>) -> Self {
        Self { compute_block }
    }

    pub fn build(&self, schema_factory: SchemaFactory) -> FullSchema {
        let schema = compute_block();
        return if todo!("translate IsExpression at Kotlin line 258") { schema } else { FullSchema::new(schema) };
    }
}

pub struct SchemaConfiguration_FromPrebuiltScopedSchema {
    pub schema_id: SchemaId,
    compute_block: Box<dyn Fn() -> EngineSchema>,
    pub lazy: bool,
}

impl SchemaConfiguration_FromPrebuiltScopedSchema {
    pub fn new(schema_id: SchemaId, compute_block: Box<dyn Fn() -> EngineSchema>, lazy: bool) -> Self {
        Self { schema_id, compute_block, lazy }
    }

    pub fn build(&self, full_schema: FullSchema) -> EngineSchema {
        return compute_block();
    }
}

// Kotlin line 315
fn schema_id(receiver: ScopeConfig) -> SchemaId { todo!("translate WhenExpression at Kotlin line 322") }

// Kotlin line 327
fn schema_view(receiver: ScopeConfig) -> SchemaView { todo!("translate WhenExpression at Kotlin line 328") }

// Kotlin line 333
pub fn scoping_mode(full_schema: EngineSchema, declared_scopes: HashSet<String>) -> SchemaScopingMode { if declared_scopes.is_empty() {
    full_schema.schema_scoping_mode();
} else {
    SchemaScopingMode::ScopeAware::new(declared_scopes);
} }

// Kotlin line 350
pub fn to_scope_config(receiver: Scoped) -> ScopeConfig { SchemaConfiguration::scope_config::Scoped::new(id, scope_ids) }
