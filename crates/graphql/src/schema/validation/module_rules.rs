//! Rules about which module a definition may be in.
use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Definition, Directive, Extension, TypeDef};
use crate::schema::schema_provenance::SchemaProvenance;

/// What comes before the name of a module in the path of its schema files.
pub const MODULE_PATH_PREFIX: &str = "partition/";

/// Source names can come from platforms with other separators.
fn with_slashes(source_name: Option<&str>) -> Option<String> {
    Some(source_name?.replace('\\', "/"))
}
/// Whether a file belongs to a tenant module: its canonical path has the owner `module`, or, for any other
/// name, it contains `module_path_prefix`.
pub(crate) fn is_in_module(source_name: Option<&str>, module_path_prefix: &str) -> bool {
    let Some(source_name) = with_slashes(source_name) else { return false };
    match SchemaProvenance::parse(Some(&source_name)) {
        Some(provenance) => provenance.scope == "module",
        None => source_name.contains(module_path_prefix),
    }
}
/// The name of the module a file belongs to: from its canonical path, or else the path component that
/// follows `module_path_prefix`. `None` when the file is in no module.
pub(crate) fn module_of(source_name: Option<&str>, module_path_prefix: &str) -> Option<String> {
    let source_name = with_slashes(source_name)?;
    if let Some(provenance) = SchemaProvenance::parse(Some(&source_name)) {
        return provenance.tenant_module();
    }
    let (_, rest) = source_name.split_once(module_path_prefix)?;
    Some(rest.split('/').next().unwrap_or_default().to_owned())
}

/// A module may not define directives and scalars, unless a plugin supplies them.
pub struct ApplicationOnlyDefinitionsRule {
    /// What precedes the module name in the names of files that do not have a canonical resource path.
    pub module_path_prefix: String,
}
impl ApplicationOnlyDefinitionsRule {
    /// Whether a file is in a module and no plugin supplied it.
    fn is_wrong(&self, source_name: Option<&str>) -> bool {
        is_in_module(source_name, &self.module_path_prefix)
            && SchemaProvenance::supplying_plugin_of(source_name).is_none()
    }
}
impl ValidationRule for ApplicationOnlyDefinitionsRule {
    fn id(&self) -> &'static str {
        "ApplicationOnlyDefinitions"
    }
    fn description(&self) -> &'static str {
        "Directives and scalars must be defined at application level, not in modules"
    }
    fn visit_directive<'s>(&self, context: &mut ValidationContext<'s>, directive: Directive<'s>) {
        if self.is_wrong(directive.source_name()) {
            let message = format!(
                "Directive '@{}' cannot be defined in a module partition. Move directive definition to \
                 application-level schema.",
                directive.name()
            );
            context.report_error("DIRECTIVE_DEFINED_IN_MODULE", message, SchemaLocation::of_directive(directive));
        }
    }
    fn visit_scalar<'s>(&self, context: &mut ValidationContext<'s>, scalar: TypeDef<'s>) {
        if self.is_wrong(scalar.source_name()) {
            let message = format!(
                "Scalar '{}' cannot be defined in a module partition. Move scalar definition to application-level \
                 schema.",
                scalar.name()
            );
            context.report_error("SCALAR_DEFINED_IN_MODULE", message, SchemaLocation::of_type(scalar));
        }
    }
}

/// The extensions of a type that are in a module, each with the name of the module.
fn module_extensions<'s>(def: TypeDef<'s>, prefix: &str) -> Vec<(Extension<'s>, String)> {
    let others = def.extensions().skip(1);
    others.filter_map(|extension| Some((extension, module_of(extension.source_name(), prefix)?))).collect()
}

/// A field that a module adds to an object of another module needs `@resolver`, since nothing else
/// would resolve it.
pub struct CrossModuleExtensionFieldsResolverRule {
    /// What precedes the module name in the names of files that do not have a canonical resource path.
    pub module_path_prefix: String,
}
impl ValidationRule for CrossModuleExtensionFieldsResolverRule {
    fn id(&self) -> &'static str {
        "CrossModuleExtensionFieldsResolver"
    }
    fn description(&self) -> &'static str {
        "Fields added by cross-module extend type must have @resolver"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        let Some(owner) = module_of(object.source_name(), &self.module_path_prefix) else { return };
        for (extension, module) in module_extensions(object, &self.module_path_prefix) {
            for field in extension.fields().filter(|it| module != owner && !it.has_applied_directive("resolver")) {
                let message = format!(
                    "Field '{}' is added by module '{module}' via `extend type {}` but is missing @resolver. All \
                     fields in a cross-module extension must have @resolver.",
                    field.coordinate(),
                    object.name()
                );
                let location = SchemaLocation::of_field(field);
                context.report_error("CROSS_MODULE_EXTENSION_FIELD_MISSING_RESOLVER", message, location);
            }
        }
    }
}

/// A module may only extend its own enums and inputs.
pub struct NoCrossModuleInputExtensionsRule {
    /// What precedes the module name in the names of files that do not have a canonical resource path.
    pub module_path_prefix: String,
}
impl NoCrossModuleInputExtensionsRule {
    /// Reports each extension of `def` in a module when the definition is in the application or in another
    /// module. `keyword` is `enum` or `input`, for the message.
    fn check(&self, context: &mut ValidationContext<'_>, def: TypeDef<'_>, keyword: &str) {
        let name = def.name();
        let owner = module_of(def.source_name(), &self.module_path_prefix);
        for (extension, module) in module_extensions(def, &self.module_path_prefix) {
            let start = format!("Module '{module}' cannot use `extend {keyword} {name}` to extend a type defined in");
            let location = SchemaLocation::new(&[name]).in_file(extension.source_name());
            match &owner {
                None => {
                    let message = format!(
                        "{start} the application schemabase. Input types defined in schemabase are closed and may \
                         not be extended by tenant modules."
                    );
                    context.report_error("APPBASE_INPUT_EXTENSION", message, location);
                }
                Some(owner) if *owner != module => {
                    let message = format!(
                        "{start} module '{owner}'. Input types must be extended only by their defining module."
                    );
                    context.report_error("CROSS_MODULE_INPUT_EXTENSION", message, location);
                }
                Some(_) => {}
            }
        }
    }
}
impl ValidationRule for NoCrossModuleInputExtensionsRule {
    fn id(&self) -> &'static str {
        "NoCrossModuleInputExtensions"
    }
    fn description(&self) -> &'static str {
        "Input types (enum, input) may not be extended by a module other than the one that defines them"
    }
    fn visit_enum<'s>(&self, context: &mut ValidationContext<'s>, def: TypeDef<'s>) {
        self.check(context, def, "enum");
    }
    fn visit_input<'s>(&self, context: &mut ValidationContext<'s>, input: TypeDef<'s>) {
        self.check(context, input, "input");
    }
}

/// `PageInfo` belongs to the application, since all modules use it.
pub struct PageInfoLocationRule {
    /// What precedes the module name in the names of files that do not have a canonical resource path.
    pub module_path_prefix: String,
}
impl ValidationRule for PageInfoLocationRule {
    fn id(&self) -> &'static str {
        "PageInfoLocation"
    }
    fn description(&self) -> &'static str {
        "PageInfo must not be defined inside a module partition"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if object.name() != "PageInfo" {
            return;
        }
        if let Some(module) = module_of(object.source_name(), &self.module_path_prefix) {
            let message = format!(
                "PageInfo must not be defined in a module partition (found in module '{module}'). Define it in \
                 src/main/cortenql/schemabase/ instead, or omit it entirely and CortenQL will generate the standard \
                 Relay definition automatically."
            );
            context.report_error("PAGE_INFO_DEFINED_IN_MODULE", message, SchemaLocation::of_type(object));
        }
    }
}
