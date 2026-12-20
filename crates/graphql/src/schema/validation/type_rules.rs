//! Rules about types and the directives on them.
use std::collections::BTreeSet;

use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Arg, Definition, Directive, Field, TypeDef, TypeDefKind};
use crate::schema::schema_provenance::SchemaProvenance;

/// CortenQL has no subscriptions. Reports each field that is not the placeholder `_`, so that the
/// location is the file that added it.
pub struct NoSubscriptionsRule;
impl ValidationRule for NoSubscriptionsRule {
    fn id(&self) -> &'static str {
        "no-subscriptions"
    }
    fn description(&self) -> &'static str {
        "Disallows subscription type definitions"
    }
    fn visit_schema(&self, context: &mut ValidationContext<'_>) {
        let Some(subscription) = context.schema().subscription_type() else { return };
        for field in subscription.fields().filter(|field| field.name() != "_") {
            let message = format!(
                "Subscription type '{}' is not allowed. CortenQL does not support GraphQL subscriptions.",
                subscription.name()
            );
            context.report_error("SUBSCRIPTION_NOT_ALLOWED", message, SchemaLocation::of_field(field));
        }
    }
}

/// Only plugins may bring along scalars that are not built in. Case does not matter.
pub struct NoCustomScalarsRule {
    /// The allowed scalar names, as given.
    built_in_scalars: BTreeSet<String>,
}
impl NoCustomScalarsRule {
    /// A rule that allows the scalars with these names, and those that plugins supply.
    pub fn new<'a>(built_in_scalars: impl IntoIterator<Item = &'a str>) -> Self {
        Self { built_in_scalars: built_in_scalars.into_iter().map(Into::into).collect() }
    }
}
impl ValidationRule for NoCustomScalarsRule {
    fn id(&self) -> &'static str {
        "NoCustomScalars"
    }
    fn description(&self) -> &'static str {
        "Only built-in GraphQL scalars are allowed"
    }
    fn visit_scalar<'s>(&self, context: &mut ValidationContext<'s>, scalar: TypeDef<'s>) {
        let is_built_in = self.built_in_scalars.iter().any(|it| it.to_lowercase() == scalar.name().to_lowercase());
        if !is_built_in && !SchemaProvenance::is_plugin_scalar(scalar) {
            let allowed: Vec<_> = self.built_in_scalars.iter().map(String::as_str).collect();
            let message = format!(
                "Custom scalar '{}' is not allowed. Define plugin scalars in plugin-supplied SDL or use built-in \
                 scalars: {}",
                scalar.name(),
                allowed.join(", ")
            );
            context.report_error("CUSTOM_SCALAR_NOT_ALLOWED", message, SchemaLocation::of_type(scalar));
        }
    }
}

/// The scalar of a plugin may only be the type of arguments that the same plugin declares.
pub struct PluginScalarReferencesRule;
impl PluginScalarReferencesRule {
    /// Reports a field or argument whose type is the scalar of a plugin, unless it is an argument in a file
    /// of the same plugin.
    fn check(context: &mut ValidationContext<'_>, scalar: TypeDef<'_>, is_arg: bool, location: SchemaLocation) {
        if !SchemaProvenance::is_plugin_scalar(scalar) {
            return;
        }
        let owner = SchemaProvenance::supplying_plugin_of(scalar.source_name());
        let supplier = SchemaProvenance::supplying_plugin_of(location.source_name.as_deref());
        if !is_arg || supplier != owner {
            let message = format!(
                "Plugin scalar '{}' from {} may only type arguments declared by plugin '{}'; this declaration is \
                 supplied by {}.",
                scalar.name(),
                scalar.source_name().unwrap_or("null"),
                owner.as_deref().unwrap_or("null"),
                location.source_name.as_deref().unwrap_or("null")
            );
            context.report_error("PLUGIN_SCALAR_REFERENCE_NOT_ALLOWED", message, location);
        }
    }
}
impl ValidationRule for PluginScalarReferencesRule {
    fn id(&self) -> &'static str {
        "PluginScalarReferences"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        Self::check(context, field.base_type(), false, SchemaLocation::of_field(field));
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        Self::check(context, arg.base_type(), true, SchemaLocation::of_field_arg(field, arg));
    }
    fn visit_directive_arg<'s>(&self, context: &mut ValidationContext<'s>, directive: Directive<'s>, arg: Arg<'s>) {
        let mut location = SchemaLocation::of_directive(directive);
        location.path.push(arg.name().into());
        Self::check(context, arg.base_type(), true, location);
    }
}

/// The scalar `BackingData` and `@backingData` need each other, and only go on a field of an object
/// that is not from an interface.
pub struct BackingDataFieldsRule;
impl ValidationRule for BackingDataFieldsRule {
    fn id(&self) -> &'static str {
        "BackingDataFields"
    }
    fn description(&self) -> &'static str {
        "BackingData type and @backingData directive must be used together on object-only fields"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        let has_type = field.base_type().name() == "BackingData";
        let has_directive = field.has_applied_directive("backingData");
        let is_input = field.containing_def().kind() == TypeDefKind::Input;
        let name = field.coordinate();
        if !has_type && !has_directive {
            return;
        }
        let (code, message) = if is_input && has_type {
            (
                "BACKING_DATA_ON_INPUT_FIELD",
                format!("BackingData cannot be used on input field {name}. It can only be used on object fields."),
            )
        } else if field.containing_def().is_interface() {
            (
                "BACKING_DATA_ON_INTERFACE_FIELD",
                format!("BackingData cannot be used on interface field {name}. It can only be used on object fields."),
            )
        } else if field.is_override() {
            (
                "BACKING_DATA_IMPLEMENTED_INTERFACE_FIELD",
                format!(
                    "Field {name} uses BackingData but implements an interface field. BackingData is not allowed on \
                     fields inherited from interfaces."
                ),
            )
        } else if !is_input && !has_directive {
            (
                "BACKING_DATA_MISSING_DIRECTIVE",
                format!(
                    "Missing @backingData directive. Field {name} has a BackingData base type, so it must have a \
                     @backingData directive."
                ),
            )
        } else if !is_input && !has_type {
            (
                "BACKING_DATA_MISSING_TYPE",
                format!(
                    "Missing BackingData type. Field {name} has a @backingData directive, which can only be used on \
                     fields with a BackingData base type."
                ),
            )
        } else {
            return;
        };
        context.report_error(code, message, SchemaLocation::of_field(field));
    }
}

/// The type in `@idOf` exists and is a `Node`.
pub struct IdOfTypeValidationRule;
impl IdOfTypeValidationRule {
    fn check<'s>(context: &mut ValidationContext<'s>, part: impl Definition<'s>, location: SchemaLocation) {
        let applied = part.applied_directive("idOf");
        let Some(name) = applied.and_then(|it| it.arguments.get("type")?.as_str()) else { return };
        match context.schema().get_type(name) {
            None => {
                let message = format!("@idOf(type: \"{name}\") references undefined type `{name}`");
                context.report_error("ID_OF_TYPE_NOT_FOUND", message, location);
            }
            Some(def) if !def.is_node() => {
                let message = format!("@idOf(type: \"{name}\") references non-Node type `{name}`");
                context.report_error("ID_OF_TYPE_NOT_NODE", message, location);
            }
            Some(_) => {}
        }
    }
}
impl ValidationRule for IdOfTypeValidationRule {
    fn id(&self) -> &'static str {
        "IdOfType"
    }
    fn description(&self) -> &'static str {
        "@idOf type parameter must reference an existing Node type"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        Self::check(context, field, SchemaLocation::of_field(field));
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        Self::check(context, arg, SchemaLocation::of_field_arg(field, arg));
    }
}

/// An interface with an `id` that some `Node` implements has to be a `Node` itself. Otherwise its
/// users cannot tell whether the `id` is a global one.
pub struct NodeInterfaceIdConsistencyRule;
impl NodeInterfaceIdConsistencyRule {
    fn check<'s>(context: &mut ValidationContext<'s>, def: TypeDef<'s>) {
        if !def.is_node() {
            return;
        }
        for parent in def.supers().filter(|it| !it.is_node() && it.field("id").is_some()) {
            let message = format!(
                "{} implements Node and also implements interface {parent}, which declares an id field but does not \
                 implement Node. {parent} must implement Node.",
                def.name(),
                parent = parent.name()
            );
            context.report_error("NODE_INTERFACE_ID_INCONSISTENT", message, SchemaLocation::new(&[def.name()]));
        }
    }
}
impl ValidationRule for NodeInterfaceIdConsistencyRule {
    fn id(&self) -> &'static str {
        "NodeInterfaceIdConsistency"
    }
    fn description(&self) -> &'static str {
        "Interfaces with an id field that are implemented alongside Node must implement Node"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        Self::check(context, object);
    }
    fn visit_interface<'s>(&self, context: &mut ValidationContext<'s>, interface: TypeDef<'s>) {
        Self::check(context, interface);
    }
}

/// `@connection`, `@edge` and `@namespaceType` say what a type is, so an extension cannot have them.
pub struct StructuralDirectivesOnBaseTypeRule;
impl ValidationRule for StructuralDirectivesOnBaseTypeRule {
    fn id(&self) -> &'static str {
        "StructuralDirectivesOnBaseType"
    }
    fn description(&self) -> &'static str {
        "Structural directives (@connection, @edge, @namespaceType) must be on the base type definition, not on \
         extend type"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        let name = object.name();
        for extension in object.extensions().skip(1) {
            for directive in ["connection", "edge", "namespaceType"] {
                if extension.has_applied_directive(directive) {
                    let message = format!(
                        "@{directive} on 'extend type {name}' is not allowed. @{directive} must be placed on the \
                         base type definition of '{name}'."
                    );
                    let location = SchemaLocation::new(&[name]).in_file(extension.source_name());
                    context.report_error("STRUCTURAL_DIRECTIVE_ON_EXTENSION", message, location);
                }
            }
        }
    }
}

/// Each field of an object with arguments has `@resolver`, unless it returns a namespace.
pub struct FieldArgumentsRequireResolverRule;
impl ValidationRule for FieldArgumentsRequireResolverRule {
    fn id(&self) -> &'static str {
        "FieldArgumentsRequireResolver"
    }
    fn description(&self) -> &'static str {
        "Object fields with arguments must have @resolver"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        if field.containing_def().is_object()
            && field.has_args()
            && !field.has_applied_directive("resolver")
            && !field.base_type().has_applied_directive("namespaceType")
        {
            let message = format!(
                "Field {} has arguments but is missing @resolver. Object fields with arguments must declare \
                 @resolver.",
                field.coordinate()
            );
            context.report_error("FIELD_WITH_ARGS_MISSING_RESOLVER", message, SchemaLocation::of_field(field));
        }
    }
}

/// Resolvers belong to the fields of objects.
pub struct NoResolverOnInterfaceFieldsRule;
impl ValidationRule for NoResolverOnInterfaceFieldsRule {
    fn id(&self) -> &'static str {
        "NoResolverOnInterfaceFields"
    }
    fn description(&self) -> &'static str {
        "Interface fields cannot declare @resolver"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        if field.containing_def().is_interface() && field.has_applied_directive("resolver") {
            let message = format!(
                "Field {} is declared on an interface and cannot use @resolver. Declare resolvers on concrete object \
                 fields instead.",
                field.coordinate()
            );
            context.report_error("RESOLVER_ON_INTERFACE_FIELD", message, SchemaLocation::of_field(field));
        }
    }
}

/// `@resolver` on a type is for a `Node`.
pub struct NoTypeResolverOnNonNodeObjectsRule;
impl ValidationRule for NoTypeResolverOnNonNodeObjectsRule {
    fn id(&self) -> &'static str {
        "NoTypeResolverOnNonNodeObjects"
    }
    fn description(&self) -> &'static str {
        "Type-level @resolver can only be applied to types that implement Node"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if object.is_node() {
            return;
        }
        for extension in object.extensions().filter(|it| it.has_applied_directive("resolver")) {
            let message = format!(
                "Type {} declares @resolver but does not implement Node. Add 'implements Node' with an 'id: ID!' \
                 field, or move @resolver to the fields it resolves.",
                object.name()
            );
            let location = SchemaLocation::new(&[object.name()]).in_file(extension.source_name());
            context.report_error("RESOLVER_ON_NON_NODE_OBJECT", message, location);
        }
    }
}
