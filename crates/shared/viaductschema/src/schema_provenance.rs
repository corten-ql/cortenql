//! What the canonical path of a schema file says about its origin.
use vd_shared_errors::throwable::IllegalArgumentException;
use vd_shared_graphql::default_schema_factory::is_default_scalar;
use vd_shared_utils::viaduct_resource_paths::ViaductResourcePaths;

use crate::viaduct_schema::{Definition, TypeDef, TypeDefKind};

type Checked<T> = Result<T, IllegalArgumentException>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaProvenance {
    /// `application`, `module` or `plugin`.
    pub scope: String,
    /// The module or plugin.
    pub owner: Option<String>,
    /// The plugin that generated the file.
    pub generator: Option<String>,
    pub relative_path: String,
}

impl SchemaProvenance {
    pub const PLUGIN_DIRECTORY: &'static str = "viaduct/schema/plugin";
    pub const BUILTIN_SCHEMA_FILE: &'static str =
        "viaduct/central-schema/plugin/viaduct.core/generated/viaduct.core/BUILTIN_SCHEMA.graphqls";

    /// `None` if this is not a canonical resource path.
    pub fn parse(source_name: Option<&str>) -> Option<Self> {
        let source_name = source_name?;
        ViaductResourcePaths::validate(source_name).ok()?;
        let parts: Vec<_> = source_name.split('/').collect();
        let is_application = parts[2] == "application";
        let origin = if is_application { 3 } else { 4 };
        let generator = (parts[origin] == "generated").then(|| parts[origin + 1].to_owned());
        let relative = origin + if generator.is_some() { 2 } else { 1 };
        Some(Self {
            scope: parts[2].into(),
            owner: (!is_application).then(|| parts[3].into()),
            generator,
            relative_path: parts[relative..].join("/"),
        })
    }
    pub fn supplying_plugin(&self) -> Option<&str> {
        self.generator.as_deref().or_else(|| self.owner.as_deref().filter(|_| self.scope == "plugin"))
    }
    pub fn tenant_module(&self) -> Option<String> {
        self.owner.as_deref().filter(|_| self.scope == "module").map(Self::module_name_from_id)
    }

    /// The plugin that supplied the file, if one did.
    pub fn supplying_plugin_of(source_name: Option<&str>) -> Option<String> {
        Self::parse(source_name)?.supplying_plugin().map(Into::into)
    }

    pub fn module_id_from_package(tenant_package: &str, tenant_package_prefix: Option<&str>) -> Checked<String> {
        let package = tenant_package.trim_matches('.');
        let prefix = tenant_package_prefix.map(|prefix| prefix.trim_matches('.')).filter(|it| !it.trim().is_empty());
        let within = prefix.and_then(|prefix| package.strip_prefix(prefix)?.strip_prefix('.'));
        let id = within.unwrap_or(package);
        ViaductResourcePaths::require_id(id)?;
        Ok(id.into())
    }
    pub fn module_name_from_id(module_id: &str) -> String {
        module_id.replace('.', "/")
    }

    pub fn plugin_error(plugins: &[String], message: &str) -> String {
        let mut distinct: Vec<&str> = vec![];
        for plugin in plugins {
            if !distinct.contains(&plugin.as_str()) {
                distinct.push(plugin);
            }
        }
        let from = if distinct.is_empty() { String::new() } else { format!(" from '{}'", distinct.join("', '")) };
        format!("Internal framework/plugin error{from}: {message}")
    }

    pub fn module_source_directory(module_id: &str) -> Checked<String> {
        directory("module", Some(module_id), None)
    }
    pub fn module_generated_directory(module_id: &str, plugin_id: &str) -> Checked<String> {
        directory("module", Some(module_id), Some(plugin_id))
    }
    pub fn plugin_source_directory(plugin_id: &str) -> Checked<String> {
        directory("plugin", Some(plugin_id), None)
    }
    pub fn plugin_generated_directory(plugin_id: &str, generator_id: &str) -> Checked<String> {
        directory("plugin", Some(plugin_id), Some(generator_id))
    }
    pub fn application_source_directory(partition: &str) -> Checked<String> {
        ViaductResourcePaths::require_id(partition)?;
        Ok(format!("{}/{partition}", directory("application", None, None)?))
    }

    /// Whether the type is a scalar that a plugin brings along.
    pub fn is_plugin_scalar(def: TypeDef<'_>) -> bool {
        def.kind() == TypeDefKind::Scalar && Self::is_plugin_scalar_name(def.name(), def.source_name())
    }
    pub fn is_plugin_scalar_name(name: &str, source_name: Option<&str>) -> bool {
        !is_default_scalar(name) && Self::supplying_plugin_of(source_name).is_some()
    }
}

fn directory(scope: &str, owner: Option<&str>, generator: Option<&str>) -> Checked<String> {
    owner.into_iter().chain(generator).try_for_each(ViaductResourcePaths::require_id)?;
    let owner = owner.map(|owner| format!("/{owner}")).unwrap_or_default();
    let origin = generator.map_or("/source".into(), |generator| format!("/generated/{generator}"));
    Ok(format!("viaduct/schema/{scope}{owner}{origin}"))
}
