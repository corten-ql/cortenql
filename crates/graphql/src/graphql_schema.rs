//! An assembled and valid schema, the counterpart of graphql-java's `GraphQLSchema`.
//!
//! [`GraphQLSchema`] is made from a `TypeDefinitionRegistry` and keeps it, so both views are available: the
//! validated `apollo-compiler` schema with extensions folded in, and the definitions as they were written.
//! [`SchemaChild`] and [`children_of_type`] list the members of a type for the scope filtering in
//! `scope_filter`.
use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, LazyLock};

use apollo_compiler::ast::{Definition, EnumValueDefinition, FieldDefinition, InputValueDefinition, Type, Value};
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::diagnostic::{Diagnostic, ToCliReport};
use apollo_compiler::schema::{Component, ComponentName, ExtendedType};
use apollo_compiler::validation::Valid;
use apollo_compiler::validation::{DiagnosticData, DiagnosticList};
use apollo_compiler::{name, Name, Node, Schema};
use cortenql_errors::error::Error;

use crate::scalars::scalar_type;
use crate::source_location::at;
use crate::type_definition_registry::TypeDefinitionRegistry;

/// All arguments and input fields of the schema, each with where it is: `Type.field`, `Input.field` or `@directive`.
pub fn input_values(schema: &Schema) -> Vec<(String, &Node<InputValueDefinition>)> {
    let mut inputs: Vec<(String, &Node<InputValueDefinition>)> = Vec::new();
    for (type_name, type_definition) in &schema.types {
        let fields = match type_definition {
            ExtendedType::Object(object) => object.fields.values().collect(),
            ExtendedType::Interface(interface) => interface.fields.values().collect(),
            ExtendedType::InputObject(input) => {
                inputs.extend(input.fields.values().map(|field| (format!("{type_name}.{}", field.name), &**field)));
                Vec::new()
            }
            _ => Vec::new(),
        };
        for field in fields {
            let arguments = field.arguments.iter();
            inputs.extend(arguments.map(|argument| (format!("{type_name}.{}", field.name), argument)));
        }
    }
    for (name, directive) in &schema.directive_definitions {
        inputs.extend(directive.arguments.iter().map(|argument| (format!("@{name}"), argument)));
    }
    inputs
}

/// Fails if a default value of an argument or input field does not fit its type, which `apollo-compiler` does
/// not check. graphql-java: `DefaultValuesAreValid`.
fn check_default_values(schema: &Schema) -> Result<(), SchemaProblem> {
    for (owner, input) in input_values(schema) {
        let Some(default) = &input.default_value else { continue };
        if !fits(schema, &input.ty, default) {
            let (default, input_type, name) = (default.serialize().no_indent(), &input.ty, &input.name);
            return Err(SchemaProblem::new(format!(
                "Invalid default value {default} for type {input_type} of '{name}' in '{owner}'{}",
                at(input.location(), &schema.sources)
            )));
        }
    }
    Ok(())
}

/// Fails if a field of a `@oneOf` input is required or has a default value. A client gives exactly one of the fields,
/// so with a required one it could never choose another, and a default value would be a second one.
/// `apollo-compiler` does not know the directive.
fn check_one_of_fields(schema: &Schema) -> Result<(), SchemaProblem> {
    let inputs = schema.types.values().filter_map(ExtendedType::as_input_object);
    for input in inputs.filter(|input| input.directives.has("oneOf")) {
        for field in input.fields.values() {
            let problem = match &field.default_value {
                Some(_) => "cannot have a default value",
                None if field.ty.is_non_null() => "has to be nullable",
                None => continue,
            };
            return Err(SchemaProblem::new(format!(
                "The field '{}.{}' {problem}, because a client gives exactly one field of a @oneOf input{}",
                input.name,
                field.name,
                at(field.location(), &schema.sources)
            )));
        }
    }
    Ok(())
}

/// Fails if the default value of an input field leads back to itself, as in `input I { a: I = {} }`. Such a
/// value has no end, so filling it in would overflow the stack. Expects that the default values fit their
/// types. Specification: `InputObjectDefaultValueHasCycle`.
fn check_default_cycles(schema: &Schema) -> Result<(), SchemaProblem> {
    let mut search = DefaultCycleSearch { schema, path: Vec::new(), finished: HashSet::new() };
    for (type_name, type_definition) in &schema.types {
        let ExtendedType::InputObject(input) = type_definition else { continue };
        for field in input.fields.values() {
            search.visit(type_name, field)?;
        }
    }
    Ok(())
}

/// Follows default values from field to field.
struct DefaultCycleSearch<'a> {
    schema: &'a Schema,
    /// The fields whose defaults lead to the current one.
    path: Vec<InputField<'a>>,
    /// The fields whose defaults have an end. Without it, the work can double with each type.
    finished: HashSet<InputField<'a>>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct InputField<'a> {
    type_name: &'a Name,
    name: &'a Name,
}

impl<'a> DefaultCycleSearch<'a> {
    /// Follows the default of `field`, if it has one.
    fn visit(&mut self, type_name: &'a Name, field: &'a InputValueDefinition) -> Result<(), SchemaProblem> {
        let key = InputField { type_name, name: &field.name };
        let Some(default) = &field.default_value else { return Ok(()) };
        if self.finished.contains(&key) {
            return Ok(());
        }
        if let Some(start) = self.path.iter().position(|visited| *visited == key) {
            let fields =
                self.path[start..].iter().chain([&key]).map(|field| format!("{}.{}", field.type_name, field.name));
            return Err(SchemaProblem::new(format!(
                "The default value of '{type_name}.{}' leads back to itself: {}{}",
                field.name,
                fields.collect::<Vec<_>>().join(", "),
                at(default.location(), &self.schema.sources)
            )));
        }
        self.path.push(key);
        self.visit_value(field.ty.inner_named_type(), default)?;
        self.path.pop();
        self.finished.insert(key);
        Ok(())
    }

    /// Follows the defaults that `value` of the type `type_name`, or a list of it, is filled up with.
    fn visit_value(&mut self, type_name: &Name, value: &'a Value) -> Result<(), SchemaProblem> {
        match value {
            Value::List(items) => items.iter().try_for_each(|item| self.visit_value(type_name, item)),
            Value::Object(given) => {
                let Some((type_name, ExtendedType::InputObject(input))) = self.schema.types.get_key_value(type_name)
                else {
                    return Ok(());
                };
                input.fields.values().try_for_each(|field| match given.iter().find(|(name, _)| *name == field.name) {
                    Some((_, value)) => self.visit_value(field.ty.inner_named_type(), value),
                    None => self.visit(type_name, field),
                })
            }
            _ => Ok(()),
        }
    }
}

/// Whether a literal without variables is a valid value of the type. graphql-java: `ValidationUtil.isValidLiteralValue`.
fn fits(schema: &Schema, expected_type: &Type, literal: &Value) -> bool {
    match (literal, expected_type) {
        (Value::Variable(_), _) => false,
        (Value::Null, _) => !expected_type.is_non_null(),
        (Value::List(items), Type::List(item) | Type::NonNullList(item)) => {
            items.iter().all(|value| fits(schema, item, value))
        }
        (_, Type::List(item) | Type::NonNullList(item)) => fits(schema, item, literal),
        (_, Type::Named(name) | Type::NonNullNamed(name)) => match schema.types.get(name) {
            Some(ExtendedType::Scalar(_)) => scalar_type(name).parse_literal(literal, &Default::default()).is_ok(),
            Some(ExtendedType::Enum(definition)) => {
                matches!(literal, Value::Enum(value) if definition.values.contains_key(value))
            }
            Some(ExtendedType::InputObject(definition)) => {
                let Value::Object(fields) = literal else { return false };
                let known = fields.iter().all(|(name, value)| {
                    definition.fields.get(name).is_some_and(|field| fits(schema, &field.ty, value))
                });
                let complete = definition.fields.values().all(|field| {
                    !field.ty.is_non_null()
                        || field.default_value.is_some()
                        || fields.iter().any(|(name, _)| *name == field.name)
                });
                let one_of = !definition.directives.has("oneOf")
                    || matches!(&fields[..], [(_, value)] if !matches!(**value, Value::Null));
                known && complete && one_of
            }
            _ => false,
        },
    }
}

/// SDL that does not parse or does not form a valid schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaProblem(String);
impl SchemaProblem {
    /// A problem with the given message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    /// A problem that lists `errors`, each with its file, line and column.
    ///
    /// The errors are not drawn with their source: `ariadne` panics on text that is not ASCII in any file but
    /// the first.
    fn of(errors: &DiagnosticList) -> Self {
        let line = |error: Diagnostic<'_, DiagnosticData>| {
            format!("Error: {}{}", error.error, at(error.error.location(), error.sources))
        };
        Self(errors.iter().map(line).collect::<Vec<_>>().join("\n"))
    }
}
impl fmt::Display for SchemaProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for SchemaProblem {}

/// Directives graphql-java puts in every schema and `apollo-compiler` does not.
static GRAPHQL_JAVA_DIRECTIVES: LazyLock<TypeDefinitionRegistry> = LazyLock::new(|| {
    let sdl = r#"
        "This directive allows results to be deferred during execution"
        directive @defer(
          "Deferred behaviour is controlled by this argument"
          if: Boolean! = true
          "A unique label that represents the fragment being deferred"
          label: String
        ) on FRAGMENT_SPREAD | INLINE_FRAGMENT

        "This directive disables error propagation when a non nullable field returns null for the given operation."
        directive @experimental_disableErrorPropagation on QUERY | MUTATION | SUBSCRIPTION

        "Indicates an Input Object is a OneOf Input Object."
        directive @oneOf on INPUT_OBJECT
    "#;
    TypeDefinitionRegistry::parse(sdl, "graphql-java-directives.graphqls").expect("the built-in directives parse")
});

/// Adds `isOneOf` to the introspection type `__Type`. `apollo-compiler` does not have it yet, and the
/// query of a tool that asks for it is refused without it.
fn add_is_one_of(schema: &mut Schema) {
    let Some(ExtendedType::Object(type_of_types)) = schema.types.get_mut("__Type") else { return };
    let field = FieldDefinition {
        description: None,
        name: name!("isOneOf"),
        arguments: Vec::new(),
        ty: Type::Named(name!("Boolean")),
        directives: Default::default(),
    };
    type_of_types.make_mut().fields.insert(name!("isOneOf"), Component::new(field));
}

/// The assembled schema plus the definitions it was made from. Cheap to clone.
/// Dereferences to the [`Schema`] of `apollo-compiler`, where extensions are folded in.
#[derive(Clone)]
pub struct GraphQLSchema {
    registry: Arc<TypeDefinitionRegistry>,
    schema: Arc<Valid<Schema>>,
}

impl GraphQLSchema {
    /// Assembles and validates the schema that `registry` describes.
    ///
    /// The definitions of `@defer`, `@experimental_disableErrorPropagation` and `@oneOf` are added to the
    /// registry unless it has its own. Fails with a [`SchemaProblem`] that lists every error when the
    /// definitions do not form a valid schema.
    pub fn make_unexecutable_schema(registry: TypeDefinitionRegistry) -> Result<Self, Error> {
        let schema = Self::assemble(registry)?;
        check_one_of_fields(&schema.schema)?;
        check_default_values(&schema.schema)?;
        check_default_cycles(&schema.schema)?;
        Ok(schema)
    }

    /// [`make_unexecutable_schema`](Self::make_unexecutable_schema) without the checks of default values, for a
    /// scoped view of a schema that was checked already. The defaults can name what the view hides, and
    /// graphql-java does not check a transformed schema either.
    pub fn assemble(mut registry: TypeDefinitionRegistry) -> Result<Self, Error> {
        registry.add_sources(GRAPHQL_JAVA_DIRECTIVES.sources());
        for directive in GRAPHQL_JAVA_DIRECTIVES.directive_definitions() {
            if registry.directive_definition(&directive.name).is_none() {
                registry.add(Definition::DirectiveDefinition(directive.clone()))?;
            }
        }
        let mut schema = Schema::builder()
            .ignore_builtin_redefinitions()
            .add_ast(&registry.to_document())
            .build()
            .map_err(|e| SchemaProblem::of(&e.errors))?;
        add_is_one_of(&mut schema);
        let schema = schema.validate().map_err(|e| SchemaProblem::of(&e.errors))?;
        Ok(Self { registry: Arc::new(registry), schema: Arc::new(schema) })
    }

    /// Parses and assembles a self-contained schema.
    ///
    /// `source_name` is reported in source locations. Fails with a [`SchemaProblem`] when the SDL does not
    /// parse or is not a valid schema.
    pub fn parse(sdl: &str, source_name: &str) -> Result<Self, Error> {
        Self::make_unexecutable_schema(TypeDefinitionRegistry::parse(sdl, source_name)?)
    }

    /// The definitions and extensions this schema was assembled from.
    pub fn registry(&self) -> &TypeDefinitionRegistry {
        &self.registry
    }

    /// Whether both handles point to the same schema.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.schema, &other.schema)
    }

    /// The address of the shared schema, usable as a cache key. The same for all handles to one schema.
    pub fn address(&self) -> usize {
        Arc::as_ptr(&self.schema).addr()
    }
}

impl Deref for GraphQLSchema {
    type Target = Schema;
    fn deref(&self) -> &Schema {
        &self.schema
    }
}

/// A member of a type: what Viaduct's `getChildrenForElement` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaChild {
    /// A field of an object or interface type.
    Field(Node<FieldDefinition>),
    /// A field of an input object type.
    InputField(Node<InputValueDefinition>),
    /// A value of an enum type.
    EnumValue(Node<EnumValueDefinition>),
    /// An interface that an object or interface type implements, by name.
    Interface(Name),
    /// A member type of a union, by name.
    UnionMember(Name),
}

/// Identifies a member within its type. A field and an interface may share a name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ChildKey {
    /// An implemented interface or a union member, which is itself a type.
    Type(Name),
    /// A field, input field or enum value.
    Member(Name),
}
impl ChildKey {
    /// The name of the member, whichever kind it is.
    pub fn name(&self) -> &Name {
        match self {
            Self::Type(name) | Self::Member(name) => name,
        }
    }
}

impl SchemaChild {
    /// The name of the field or enum value, or of the interface or member type.
    pub fn name(&self) -> &Name {
        match self {
            Self::Field(field) => &field.name,
            Self::InputField(field) => &field.name,
            Self::EnumValue(value) => &value.value,
            Self::Interface(name) | Self::UnionMember(name) => name,
        }
    }

    /// The key that identifies this member among the children of its type.
    pub fn key(&self) -> ChildKey {
        match self {
            Self::Interface(name) | Self::UnionMember(name) => ChildKey::Type(name.clone()),
            _ => ChildKey::Member(self.name().clone()),
        }
    }

    /// The named type this member refers to. Enum values refer to none.
    pub fn referenced_type(&self) -> Option<&Name> {
        match self {
            Self::Field(field) => Some(field.ty.inner_named_type()),
            Self::InputField(field) => Some(field.ty.inner_named_type()),
            Self::EnumValue(_) => None,
            Self::Interface(name) | Self::UnionMember(name) => Some(name),
        }
    }
}

/// Fields before interfaces. `None` for scalars, which have no members.
pub fn children_of_type(type_definition: &ExtendedType) -> Option<Vec<SchemaChild>> {
    Some(match type_definition {
        ExtendedType::Scalar(_) => return None,
        ExtendedType::Object(t) => fields_and_interfaces(&t.fields, &t.implements_interfaces),
        ExtendedType::Interface(t) => fields_and_interfaces(&t.fields, &t.implements_interfaces),
        ExtendedType::InputObject(t) => t.fields.values().map(|f| SchemaChild::InputField(f.node.clone())).collect(),
        ExtendedType::Enum(t) => t.values.values().map(|v| SchemaChild::EnumValue(v.node.clone())).collect(),
        ExtendedType::Union(t) => t.members.iter().map(|m| SchemaChild::UnionMember(m.name.clone())).collect(),
    })
}

/// The fields in declaration order, then the implemented interfaces.
fn fields_and_interfaces(
    fields: &IndexMap<Name, Component<FieldDefinition>>,
    interfaces: &IndexSet<ComponentName>,
) -> Vec<SchemaChild> {
    let fields = fields.values().map(|f| SchemaChild::Field(f.node.clone()));
    fields.chain(interfaces.iter().map(|i| SchemaChild::Interface(i.name.clone()))).collect()
}
