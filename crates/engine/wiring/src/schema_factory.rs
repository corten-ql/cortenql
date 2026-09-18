// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/SchemaFactory.kt
use std::collections::{HashMap, HashSet};
use vd_shared_bootstrap::viaduct_resource_indexes::ViaductResourceIndexes;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::coroutine_interop::CoroutineInterop;
use vd_engine_runtime::default_coroutine_interop::DefaultCoroutineInterop;
use vd_shared_graphql::scalars::Scalars;
use vd_shared_viaductschema::schema_provenance::SchemaProvenance;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::schema_definition_reconciler::SchemaDefinitionReconciler;
use vd_shared_viaductschema::schema_validator::SchemaValidator;
use vd_shared_viaductschema::plugin_scalar_references_rule::PluginScalarReferencesRule;
use vd_shared_graphql::default_schema_factory::DefaultSchemaFactory;
use vd_shared_utils::classpath_resource_index::ClasspathResourceIndex;
use vd_shared_utils::viaduct_resource_paths::ViaductResourceClaims;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;
use vd_shared_utils::logger_property::logger;

// Kotlin line 32
pub struct SchemaFactory {
    coroutine_interop: CoroutineInterop,
}

impl SchemaFactory {
    pub fn new(coroutine_interop: CoroutineInterop) -> Self {
        Self { coroutine_interop }
    }

    pub fn from_sdl(&self, sdl: String) -> EngineSchema {
        return schema_from_sdl(sdl, self.coroutine_interop);
    }

    pub fn from_prebuilt_type_definition_registry(&self, type_registry: TypeDefinitionRegistry) -> EngineSchema {
        return schema_from_type_definition_registry(type_registry, self.coroutine_interop, None, false, true);
    }

    pub fn from_resources(&self, grt_package_prefix: Option<String>, files_included: Option<Regex>) -> EngineSchema {
        return schema_from_runtime_schema_files(grt_package_prefix, files_included.unwrap_or_else(|| Regex::new(".*graphqls".to_owned())), Thread::current_thread()::context_class_loader.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 63").java.class_loader));
    }

    pub fn from_resources(&self, grt_package_prefix: Option<String>, files_included: Option<Regex>, class_loader: ClassLoader) -> EngineSchema { schema_from_runtime_schema_files(grt_package_prefix, files_included.unwrap_or_else(|| Regex::new(".*graphqls".to_owned())), class_loader) }

    fn schema_from_runtime_schema_files(&self, grt_package_prefix: Option<String>, files_included: Regex, class_loader: ClassLoader) -> EngineSchema {
        let resource_contents = HashMap::new();
        let claims = ViaductResourceClaims::new();
        todo!("translate DestructuringDeclaration at Kotlin line 85");
        log.debug("Got {} resources for pattern {} in {}".to_owned(), resources.len(), files_included.to_string(), elapsed_time);
        if resources.is_empty() {
            todo!("map exception to Result at Kotlin line 120");
        };
        let sdl = resource_contents.values.join_to_string("\n".to_owned());
        if sdl.is_blank() {
            todo!("map exception to Result at Kotlin line 128");
        };
        return todo!("translate TryExpression at Kotlin line 134");
    }

    fn schema_from_sdl(&self, sdl: String, coroutine_interop: CoroutineInterop, custom_scalars: Option<Vec<GraphQLScalarType>>, source_files: Option<Vec<String>>) -> EngineSchema {
        if sdl.trim().is_empty() {
            let source_info = if todo!("translate SafeQualifiedExpression at Kotlin line 164") == true {
                todo!("translate StringTemplateExpression at Kotlin line 165");
            } else {
                "".to_owned();
            };
            todo!("map exception to Result at Kotlin line 169");
        };
        let tdr = todo!("translate TryExpression at Kotlin line 175");
        return schema_from_type_definition_registry(tdr, coroutine_interop, custom_scalars, true, false);
    }

    fn schema_from_type_definition_registry(&self, type_registry: TypeDefinitionRegistry, coroutine_interop: CoroutineInterop, custom_scalars: Option<Vec<GraphQLScalarType>>, add_default_schema_components: bool, use_applied_directives_only: bool) -> EngineSchema {
        if add_default_schema_components {
            todo!("translate TryExpression at Kotlin line 206");
        };
        let plugin_scalars = type_registry.scalars().values.todo!("translate CallExpression at Kotlin line 217").todo!("translate CallExpression at Kotlin line 218");
        let defined_scalars = DefaultSchemaFactory::default_scalars() + (custom_scalars.unwrap_or_else(|| HashSet::new())) + plugin_scalars;
        let actual_wiring_factory = ViaductWiringFactory::new(coroutine_interop);
        let wiring = RuntimeWiring::new_runtime_wiring()::wiring_factory(actual_wiring_factory)::todo!("translate CallExpression at Kotlin line 221")::build();
        let options = SchemaGenerator::options::default_options()::use_applied_directives_only(use_applied_directives_only);
        let schema = if has_schema_level_metadata(type_registry) {
            SchemaGenerator::new()::make_executable_schema(options, type_registry, wiring);
        } else {
            FastSchemaGenerator::new()::make_executable_schema(options, type_registry, wiring);
        };
        if plugin_scalars.is_not_empty() {
            let schema_model = ViaductSchema::from_type_definition_registry(type_registry);
            let scalar_errors = SchemaValidator::new(vec![vec![PluginScalarReferencesRule::new()]])::validate(schema_model);
            todo!("translate CallExpression at Kotlin line 241");
        };
        return EngineSchema::new(schema);
    }

    fn has_schema_level_metadata(&self, type_registry: TypeDefinitionRegistry) -> bool {
        let schema_definition = type_registry.schema_definition().get_or_null();
        return (todo!("translate SafeQualifiedExpression at Kotlin line 248") == true) || type_registry.schema_extension_definitions.is_not_empty();
    }
}

pub struct SchemaFactory_Companion {
    log: Inferred,
}

impl SchemaFactory_Companion {
    pub fn new() -> Self {
        Self { log: todo!("derive property at Kotlin line 36") }
    }
}
