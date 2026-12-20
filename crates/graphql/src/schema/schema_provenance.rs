//! What the canonical path of a schema file says about its origin.
use crate::default_schema_factory::is_default_scalar;
use crate::schema::cortenql_schema::{Definition, TypeDef, TypeDefKind};
use crate::schema::resource_paths::CortenQLResourcePaths;

/// Where a schema file comes from, read from its path `cortenql/<artifact>/<owner>/<origin>/<file>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SchemaProvenance {
    /// `application`, `module` or `plugin`.
    pub scope: String,
    /// The module or plugin.
    pub owner: Option<String>,
    /// The plugin that generated the file.
    pub generator: Option<String>,
    /// The path of the file below its origin, with `/` between components.
    pub relative_path: String,
}

impl SchemaProvenance {
    /// `None` if this is not a canonical resource path.
    pub fn parse(source_name: Option<&str>) -> Option<Self> {
        let source_name = source_name?;
        CortenQLResourcePaths::validate(source_name).ok()?;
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
    /// The plugin that generated the file, or the plugin that owns it. `None` for files that developers of
    /// the application or of a module wrote.
    pub fn supplying_plugin(&self) -> Option<&str> {
        self.generator.as_deref().or_else(|| self.owner.as_deref().filter(|_| self.scope == "plugin"))
    }
    /// The name of the tenant module that owns the file, with `/` in place of the dots of its ID.
    pub fn tenant_module(&self) -> Option<String> {
        self.owner.as_deref().filter(|_| self.scope == "module").map(Self::module_name_from_id)
    }

    /// The plugin that supplied the file, if one did.
    pub fn supplying_plugin_of(source_name: Option<&str>) -> Option<String> {
        Self::parse(source_name)?.supplying_plugin().map(Into::into)
    }

    /// The name of a module from its ID: dots become slashes.
    pub fn module_name_from_id(module_id: &str) -> String {
        module_id.replace('.', "/")
    }

    /// The message for an error that plugins caused, naming each plugin once in the order given.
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

    /// Whether the type is a scalar that a plugin brings along.
    pub fn is_plugin_scalar(def: TypeDef<'_>) -> bool {
        def.kind() == TypeDefKind::Scalar && Self::is_plugin_scalar_name(def.name(), def.source_name())
    }
    /// Whether `name` is not a default scalar and `source_name` is the path of a file that a plugin supplied.
    pub fn is_plugin_scalar_name(name: &str, source_name: Option<&str>) -> bool {
        !is_default_scalar(name) && Self::supplying_plugin_of(source_name).is_some()
    }
}
