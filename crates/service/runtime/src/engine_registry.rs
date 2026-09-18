// Draft only. Source core/service/runtime/src/main/kotlin/viaduct/service/runtime/EngineRegistry.kt
use std::collections::{HashMap, HashSet};
use vd_engine_wiring::engine_factory::EngineFactory;
use vd_engine_wiring::schema_factory::SchemaFactory;
use vd_engine_api::engine::Engine;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_schema::FullSchema;
use vd_shared_graphql::scoped_schema_builder::SchemaView;
use vd_shared_graphql::scoped_schema_builder::ScopedSchemaBuilder;
use vd_service_api::schema_id::SchemaId;
use vd_shared_utils::async_extensions::parallel_map;
use vd_shared_utils::logger_property::logger;

// Kotlin line 28
pub struct EngineRegistry {
    schemas_by_id: HashMap<SchemaId, Lazy<EngineSchema>>,
    full_schema: FullSchema,
    document_provider_factory: DocumentProviderFactory,
    engine_factory: EngineFactory,
    engines_by_schema_id_and_kind: Inferred,
    full_schema_engines_by_kind: Inferred,
}

impl EngineRegistry {
    pub fn new(schemas_by_id: HashMap<SchemaId, Lazy<EngineSchema>>, full_schema: FullSchema, document_provider_factory: DocumentProviderFactory) -> Self {
        Self { schemas_by_id, full_schema, document_provider_factory, engine_factory: todo!("derive property at Kotlin line 181"), engines_by_schema_id_and_kind: ConcurrentHashMap::new(), full_schema_engines_by_kind: ConcurrentHashMap::new() }
    }

    pub fn get_all_schemas(&self) -> HashMap<SchemaId, Lazy<EngineSchema>> {
        return self.schemas_by_id;
    }

    pub fn get_full_schema(&self) -> FullSchema { self.full_schema }

    pub fn get_base_schema_view(&self) -> EngineSchema {
        todo!("translate SafeQualifiedExpression at Kotlin line 55");
        let base_graph_ql_schema = ScopedSchemaBuilder::new(self.full_schema.schema, self.full_schema.schema_scoping_mode(), vec![])::build(SchemaView::base)::filtered;
        return if todo!("translate BinaryExpression at Kotlin line 62") {
            self.full_schema;
        } else {
            self.full_schema.copy(base_graph_ql_schema);
        };
    }

    pub fn set_engine_factory(&self, engine_factory: EngineFactory) {
        if todo!("translate CallableReferenceExpression at Kotlin line 189").is_initialized {
            todo!("map exception to Result at Kotlin line 190");
        };
        self.engine_factory = engine_factory;
    }

    pub fn get_registered_schema_ids(&self) -> HashSet<SchemaId> { self.schemas_by_id.keys }

    pub fn get_engine(&self, schema_id: SchemaId) -> Engine {
        check_engine_factory_initialized();
        return get_engine(schema_id, self.engine_factory.default_engine_kind);
    }

// REVIEW excluded engine selector:     pub fn get_engine(&self, schema_id: SchemaId, kind: EngineKind) -> Engine {
        check_engine_factory_initialized();
        return self.engines_by_schema_id_and_kind.todo!("translate CallExpression at Kotlin line 225");
    }

    pub fn get_full_schema_engine(&self) -> Engine {
        check_engine_factory_initialized();
        return get_full_schema_engine(self.engine_factory.default_engine_kind);
    }

// REVIEW excluded engine selector:     pub fn get_full_schema_engine(&self, kind: EngineKind) -> Engine {
        check_engine_factory_initialized();
        return self.full_schema_engines_by_kind.todo!("translate CallExpression at Kotlin line 248");
    }

    pub fn get_schema(&self, schema_id: SchemaId) -> EngineSchema {
        let maybe_lazy_schema = self.schemas_by_id[schema_id].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 264"));
        if !maybe_lazy_schema.is_initialized() {
            log.info("Schema for schema ID {} is being initialized lazily. This may take time...".to_owned(), schema_id);
            return todo!("translate CallExpression at Kotlin line 267").todo!("translate CallExpression at Kotlin line 269");
        };
        return maybe_lazy_schema.value;
    }

    pub fn get_graph_ql_engine_donotuse(&self, schema_id: SchemaId) -> GraphQL {
        let engine = get_engine(schema_id);
        todo!("translate AnnotatedExpression at Kotlin line 295");
    }

    pub fn get_full_schema_graph_ql_engine_donotuse(&self) -> GraphQL {
        let engine = get_full_schema_engine();
        todo!("translate AnnotatedExpression at Kotlin line 308");
    }

    fn check_engine_factory_initialized(&self) {
        if !todo!("translate CallableReferenceExpression at Kotlin line 314").is_initialized {
            todo!("map exception to Result at Kotlin line 315");
        };
    }

// REVIEW excluded engine selector:     fn create_engine(&self, schema_id: SchemaId, kind: EngineKind) -> Engine {
        let schema = get_schema(schema_id);
        let document_provider = self.document_provider_factory.create(schema_id, schema);
        return self.engine_factory.create(kind, schema, document_provider);
    }

// REVIEW excluded engine selector:     fn create_full_schema_engine(&self, kind: EngineKind) -> Engine {
        let document_provider = self.document_provider_factory.create(InternalFullSchemaId, self.full_schema);
        return self.engine_factory.create(kind, self.full_schema, document_provider);
    }
}

pub struct EngineRegistry_SchemaNotFoundException {
    pub schema_id: SchemaId,
}

impl EngineRegistry_SchemaNotFoundException {
    pub fn new(schema_id: SchemaId) -> Self {
        Self { schema_id }
    }
}

pub struct EngineRegistry_Companion {
    log: Inferred,
}

impl EngineRegistry_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 78") }
    }
}

pub struct EngineRegistry_Companion_InternalFullSchemaId {

}

impl EngineRegistry_Companion_InternalFullSchemaId {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct EngineRegistry_Factory {
    schema_factory: SchemaFactory,
    document_provider_factory: DocumentProviderFactory,
}

impl EngineRegistry_Factory {
    pub fn new(schema_factory: SchemaFactory, document_provider_factory: DocumentProviderFactory) -> Self {
        Self { schema_factory, document_provider_factory }
    }

    pub fn create(&self, config: SchemaConfiguration) -> EngineRegistry { todo!("translate CallExpression at Kotlin line 100") }

    async fn create_async(&self, config: SchemaConfiguration) -> EngineRegistry { todo!("translate CallExpression at Kotlin line 115").todo!("translate CallExpression at Kotlin line 133") }

    pub fn create_with_reused_schemas(&self, existing_registry: EngineRegistry) -> EngineRegistry {
        let all_schemas = existing_registry.get_all_schemas();
        return EngineRegistry::new(all_schemas, existing_registry.full_schema, self.document_provider_factory);
    }

    async fn build_scoped_schemas(&self, scoped_schemas: HashMap<SchemaId, ScopedSchemaConfig>, full_schema: FullSchema) -> Vec<(SchemaId, Lazy<EngineSchema>)> { scoped_schemas.entries.todo!("translate CallExpression at Kotlin line 166").to_list() }
}
