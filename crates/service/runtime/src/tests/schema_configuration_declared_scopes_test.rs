// Draft only. Source core/service/runtime/src/test/kotlin/viaduct/service/runtime/SchemaConfigurationDeclaredScopesTest.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::FullSchema;
use vd_shared_scoping::schema_scoping::SchemaScoping;
use vd_shared_scoping::schema_scoping_manifest::SchemaScopingManifest;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 16
pub struct SchemaConfigurationDeclaredScopesTest {
    scoping: Inferred,
}

impl SchemaConfigurationDeclaredScopesTest {
    pub fn new() -> Self {
        Self { scoping: SchemaScoping::new(set_of("default".to_owned()), map_of(todo!("translate BinaryExpression at Kotlin line 23"))) }
    }

    pub fn the_declared_universe_survives_a_context_loader_swapped_between_configuration_and_read(&self, root: File) {
        let declaring = class_loader_over(root);
        let declared_scopes = todo!("translate CallExpression at Kotlin line 32");
        let resolved = todo!("translate CallExpression at Kotlin line 35");
        assert_eq!(set_of("default".to_owned()), resolved);
    }

    pub fn a_configuration_time_loader_without_a_manifest_declares_nothing(&self) {
        let declared_scopes = todo!("translate CallExpression at Kotlin line 44");
        assert_eq!(HashSet::new(), declared_scopes.value);
    }

    pub fn a_scoped_view_of_a_wildcard_only_schema_builds_only_when_a_universe_is_declared(&self) {
        let full = FullSchema::new(EngineRegistryTest::create_schema_from_sdl(WILDCARD_ONLY_SDL));
        let scoped = SchemaConfiguration::scope_config::Scoped::new("publicSchema".to_owned(), set_of("default".to_owned()));
        let message = todo!("translate PostfixExpression at Kotlin line 56");
        assert!(message.contains("unscoped schema".to_owned()), message);
        assert_not_null(SchemaConfiguration::scoped_schema_config::Derived::new(scoped, false, lazy_of(set_of("default".to_owned())))::build(full));
    }

    pub fn a_view_naming_a_scope_the_declaration_omits_is_rejected_even_when_the_schema_mentions_it(&self) {
        let full = FullSchema::new(EngineRegistryTest::create_schema_from_sdl(TWO_SCOPE_SDL));
        let extras_only = SchemaConfiguration::scope_config::Scoped::new("extrasSchema".to_owned(), set_of("extras".to_owned()));
        assert_not_null(SchemaConfiguration::scoped_schema_config::Derived::new(extras_only, false)::build(full));
        let message = todo!("translate PostfixExpression at Kotlin line 75");
        assert!(message.contains("unknown scopes: [extras]".to_owned()), message);
    }

    pub fn a_base_only_configuration_reads_no_definitions_so_an_ambiguous_classpath_cannot_fail_it(&self, root: File) {
        let ambiguous = class_loader_over(root, "one".to_owned(), "two".to_owned());
        let full = FullSchema::new(EngineRegistryTest::create_schema_from_sdl(TWO_SCOPE_SDL));
        let base_only = todo!("translate CallExpression at Kotlin line 90");
        assert_not_null(base_only.scoped_schemas.get_value(SchemaId::base).build(full));
        let also_scoped = todo!("translate CallExpression at Kotlin line 95");
        todo!("translate CallExpression at Kotlin line 103");
    }

    fn with_context_class_loader<T>(&self, class_loader: ClassLoader, block: Box<dyn Fn() -> T>) -> T {
        let thread = Thread::current_thread();
        let original = thread.context_class_loader;
        thread.context_class_loader = class_loader;
        return todo!("translate TryExpression at Kotlin line 115");
    }

    fn class_loader_over(&self, root: File, names: String) -> URLClassLoader {
        let roots = if names.is_empty() { vec![root] } else { names.todo!("translate CallExpression at Kotlin line 126") };
        let urls = roots.todo!("translate CallExpression at Kotlin line 127");
        return URLClassLoader::new(urls.to_typed_array(), None);
    }
}

pub struct SchemaConfigurationDeclaredScopesTest_Companion {
    pub wildcard_only_sdl: String,
    pub two_scope_sdl: String,
}

impl SchemaConfigurationDeclaredScopesTest_Companion {
    pub fn new() -> Self {
        Self { wildcard_only_sdl: todo!("translate StringTemplateExpression at Kotlin line 138"), two_scope_sdl: todo!("translate StringTemplateExpression at Kotlin line 146") }
    }
}
