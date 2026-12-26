//! Rules about types and the directives on them.
use std::collections::BTreeSet;

use apollo_compiler::Name;

use super::{SchemaLocation, ValidationContext, ValidationRule};
use crate::schema::cortenql_schema::{Arg, Definition, Field, TypeDef, TypeDefKind};

/// The fields of the subscription type get their events from a resolver, which is called once for each client.
pub struct SubscriptionFieldsRule;
impl ValidationRule for SubscriptionFieldsRule {
    fn id(&self) -> &'static str {
        "SubscriptionFields"
    }
    fn description(&self) -> &'static str {
        "Subscription fields must have @resolver"
    }
    fn visit_schema(&self, context: &mut ValidationContext<'_>) {
        let Some(subscription) = context.schema().subscription_type() else { return };
        for field in subscription.fields().filter(|field| field.name() != "_") {
            if !field.has_applied_directive("resolver") {
                let message = format!("Subscription field {} needs @resolver.", field.coordinate());
                context.report_error("SUBSCRIPTION_FIELD_MISSING_RESOLVER", message, SchemaLocation::of_field(field));
            }
        }
    }
}

/// A schema may only define the scalars that are built in.
pub struct NoCustomScalarsRule {
    /// The allowed scalar names, as given.
    built_in_scalars: BTreeSet<String>,
}
impl NoCustomScalarsRule {
    /// A rule that allows the scalars with these names.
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
        if !self.built_in_scalars.contains(scalar.name()) {
            let allowed: Vec<_> = self.built_in_scalars.iter().map(String::as_str).collect();
            let message = format!(
                "Custom scalar '{}' is not allowed. Use one of the built-in scalars: {}",
                scalar.name(),
                allowed.join(", ")
            );
            context.report_error("CUSTOM_SCALAR_NOT_ALLOWED", message, SchemaLocation::of_type(scalar));
        }
    }
}

/// The scalar `BackingData` and `@backingData` need each other, and only go on a field of an object
/// that is not from an interface. The class in the directive is a type of Rust with its path.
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
        } else if let Some(class) = backing_class(field).filter(|class| !is_rust_type(class)) {
            (
                "BACKING_DATA_CLASS_NOT_RUST_TYPE",
                format!(
                    "Field {name} has @backingData(class: \"{class}\"), which is not a Rust type with its path, such \
                     as \"crate::films::Cast\"."
                ),
            )
        } else {
            return;
        };
        context.report_error(code, message, SchemaLocation::of_field(field));
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        if arg.base_type().name() == "BackingData" {
            let message = format!(
                "BackingData cannot be used on argument '{}' of field {}. It can only be used on object fields.",
                arg.name(),
                field.coordinate()
            );
            context.report_error("BACKING_DATA_ON_ARGUMENT", message, SchemaLocation::of_field_arg(field, arg));
        }
    }
}

/// The Rust type that `@backingData` names.
fn backing_class(field: Field<'_>) -> Option<&str> {
    field.applied_directive("backingData")?.arguments.get("class")?.as_str()
}
/// The words that cannot be a name in a path. `crate` can start one. `self` and `super` can too, but
/// the generated code uses the type in several modules, where they would mean different ones.
const RUST_KEYWORDS: [&str; 38] = [
    "Self", "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static",
    "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "yield",
];

/// Whether the text can be a type in generated code: a name with its path, which can have others in `<>`, or any number
/// of them in `()`. The generated code is in a module of its own, so only the types of Rust itself need no path.
fn is_rust_type(class: &str) -> bool {
    after_type(class).is_some_and(str::is_empty)
}
/// What follows the type that the text starts with. `None` if it starts with something else.
fn after_type(text: &str) -> Option<&str> {
    let text = text.trim_start();
    if let Some(types) = text.strip_prefix('(') {
        let after_unit = types.trim_start().strip_prefix(')').map(str::trim_start);
        return after_unit.or_else(|| after_types(types, ')'));
    }
    let mut rest = text.strip_prefix("::").unwrap_or(text);
    let mut names = vec![];
    loop {
        let raw = rest.strip_prefix("r#");
        rest = raw.unwrap_or(rest);
        let (name, after) = rest.split_at(rest.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(rest.len()));
        if !Name::is_valid_syntax(name) || raw.is_none() && RUST_KEYWORDS.contains(&name) {
            return None;
        }
        names.push(name);
        let after = after.trim_start();
        rest = after.strip_prefix('<').map_or(Some(after), |types| after_types(types, '>'))?;
        let Some(next) = rest.strip_prefix("::") else { break };
        rest = next;
    }
    let is_of_rust = |name: &str| {
        name.starts_with(char::is_lowercase) && name != "crate" || ["Box", "Option", "String", "Vec"].contains(&name)
    };
    (names.len() > 1 || is_of_rust(names[0])).then_some(rest)
}
/// Like [`after_type`], for one or more types with commas between them, up to the bracket that ends them.
fn after_types(mut text: &str, end: char) -> Option<&str> {
    loop {
        text = after_type(text)?;
        let after_comma = text.strip_prefix(',').map(str::trim_start);
        if let Some(rest) = after_comma.unwrap_or(text).strip_prefix(end) {
            return Some(rest.trim_start());
        }
        text = after_comma?;
    }
}

/// The type that `@idOf` names, if the part has the directive.
fn id_of<'s>(part: impl Definition<'s>) -> Option<&'s str> {
    part.applied_directive("idOf")?.arguments.get("type")?.as_str()
}

/// `@idOf` is on an `ID`, and its type exists and is a `Node`.
pub struct IdOfTypeValidationRule;
impl IdOfTypeValidationRule {
    fn check<'s>(
        context: &mut ValidationContext<'s>,
        part: impl Definition<'s>,
        base_type: &str,
        location: SchemaLocation,
    ) {
        let Some(name) = id_of(part) else { return };
        if base_type != "ID" {
            let message = format!("@idOf(type: \"{name}\") is only for the type ID, not for {base_type}");
            context.report_error("ID_OF_ON_OTHER_TYPE", message, location);
            return;
        }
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
        "@idOf must be on an ID, and its type parameter must reference an existing Node type"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        Self::check(context, field, &field.ty().base_type, SchemaLocation::of_field(field));
    }
    fn visit_field_arg<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>, arg: Arg<'s>) {
        Self::check(context, arg, &arg.ty().base_type, SchemaLocation::of_field_arg(field, arg));
    }
}

/// All types that have a field agree on whose ID it is: the `id` of a node is its own, and `@idOf` is the same
/// in an interface and in what implements it. A type may name a node that is narrower than that of its interface.
pub struct IdOfConsistencyRule;
impl ValidationRule for IdOfConsistencyRule {
    fn id(&self) -> &'static str {
        "IdOfConsistency"
    }
    fn description(&self) -> &'static str {
        "@idOf must fit the id of a Node and the same field of the interfaces"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        let def = field.containing_def();
        if !def.kind().is_output_record() {
            return;
        }
        let target = id_of(field);
        if def.is_node() && field.name() == "id" {
            if let Some(name) = target.filter(|name| *name != def.name()) {
                let message = format!(
                    "{} is the ID of the node itself, so it cannot have @idOf(type: \"{name}\")",
                    field.coordinate()
                );
                context.report_error("ID_OF_ON_NODE_ID", message, SchemaLocation::of_field(field));
            }
            return;
        }
        let schema = context.schema();
        let objects = |name: &str| schema.get_type(name).map(TypeDef::possible_object_types).unwrap_or_default();
        let show = |target: Option<&str>| target.map_or("no @idOf".into(), |name| format!("@idOf(type: \"{name}\")"));
        for inherited in def.supers().filter_map(|parent| parent.field(field.name())) {
            let expected = id_of(inherited);
            let fits = match (target, expected) {
                (Some(name), Some(wider)) if name != wider => {
                    let wider = objects(wider);
                    objects(name).iter().all(|object| wider.contains(object))
                }
                (target, expected) => target == expected,
            };
            if !fits {
                let message = format!(
                    "{} has {}, but {} has {}. Both must be the same.",
                    field.coordinate(),
                    show(target),
                    inherited.coordinate(),
                    show(expected)
                );
                context.report_error("ID_OF_DIFFERS_FROM_INTERFACE", message, SchemaLocation::of_field(field));
            }
        }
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
            context.report_error("NODE_INTERFACE_ID_INCONSISTENT", message, SchemaLocation::of_type(def));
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

/// A selective resolver looks at what is selected on its result, and nothing is on a scalar or an enum.
pub struct SelectiveResolverNeedsSubfieldsRule;
impl ValidationRule for SelectiveResolverNeedsSubfieldsRule {
    fn id(&self) -> &'static str {
        "SelectiveResolverNeedsSubfields"
    }
    fn description(&self) -> &'static str {
        "@resolver(isSelective: true) is for fields with subfields"
    }
    fn visit_field<'s>(&self, context: &mut ValidationContext<'s>, field: Field<'s>) {
        let resolver = field.applied_directive("resolver");
        let is_selective = resolver.and_then(|resolver| resolver.arguments.get("isSelective")?.as_bool());
        if is_selective == Some(true) && matches!(field.base_type().kind(), TypeDefKind::Scalar | TypeDefKind::Enum) {
            let message = format!(
                "Field {} has @resolver(isSelective: true), but nothing can be selected on its type {}. Remove \
                 isSelective.",
                field.coordinate(),
                field.base_type().name()
            );
            context.report_error("SELECTIVE_RESOLVER_WITHOUT_SUBFIELDS", message, SchemaLocation::of_field(field));
        }
    }
}

/// A node can be loaded by its ID, for which its type needs `@resolver`.
pub struct NodesRequireResolverRule;
impl ValidationRule for NodesRequireResolverRule {
    fn id(&self) -> &'static str {
        "NodesRequireResolver"
    }
    fn description(&self) -> &'static str {
        "Object types that implement Node must have @resolver"
    }
    fn visit_object<'s>(&self, context: &mut ValidationContext<'s>, object: TypeDef<'s>) {
        if object.is_node() && !object.has_applied_directive("resolver") {
            let name = object.name();
            let message = format!(
                "Type {name} implements Node but is missing @resolver, so it could not be loaded by its ID. Add \
                 @resolver to the type, or do not implement Node."
            );
            context.report_error("NODE_MISSING_RESOLVER", message, SchemaLocation::of_type(object));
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
