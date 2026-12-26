//! The directives, scalars and types that CortenQL adds to every schema.
use std::sync::LazyLock;

use apollo_compiler::ast::{Definition, FieldDefinition, ObjectTypeDefinition, OperationType, Type};
use apollo_compiler::parser::SourceSpan;
use apollo_compiler::{name, Name, Node};
use cortenql_errors::throwable::{IllegalStateException, Throwable};

use crate::source_location::at;
use crate::type_definition_registry::{TypeDefinitionRegistry, GRAPHQL_SPECIFICATION_SCALARS};

/// The source name of every definition that comes from here.
pub const SDL_FILENAME: &str = "cortenql_default_schema.graphqls";

/// A directive that CortenQL defines itself and adds to every schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultDirective {
    /// `@resolver(isSelective, isBatching)`: the field, or the node type, has a resolver.
    Resolver,
    /// `@backingData(class)`: the field holds backing data of the named class.
    BackingData,
    /// `@scope(to)`: the scopes in which a type is visible. Repeatable.
    Scope,
    /// `@inaccessible`, on field definitions.
    Inaccessible,
    /// `@idOf(type)`: the field or argument holds a global ID of the named type.
    IdOf,
    /// `@connection`: the object type is a Relay connection.
    Connection,
    /// `@edge`: the object type is a Relay edge.
    Edge,
    /// `@namespaceType`: the object type only groups fields under a root type.
    NamespaceType,
    /// `@parent`: the field resolves to the object it is selected on.
    Parent,
}

impl DefaultDirective {
    /// Every variant, in the order the definitions are added to a schema.
    pub const VALUES: [Self; 9] = [
        Self::Resolver,
        Self::BackingData,
        Self::Scope,
        Self::Inaccessible,
        Self::IdOf,
        Self::Connection,
        Self::Edge,
        Self::NamespaceType,
        Self::Parent,
    ];

    /// The name of the directive in SDL, without the `@`.
    pub const fn directive_name(self) -> &'static str {
        match self {
            Self::Resolver => "resolver",
            Self::BackingData => "backingData",
            Self::Scope => "scope",
            Self::Inaccessible => "inaccessible",
            Self::IdOf => "idOf",
            Self::Connection => "connection",
            Self::Edge => "edge",
            Self::NamespaceType => "namespaceType",
            Self::Parent => "parent",
        }
    }
}

/// The SDL of everything this module can add: the directives, the scalars, `PageInfo`, `Node` and the
/// `node` and `nodes` query fields.
const DEFAULT_SDL: &str = r#"
"@resolver directive"
directive @resolver(isSelective: Boolean! = false, isBatching: Boolean! = false) on FIELD_DEFINITION | OBJECT

"@backingData directive"
directive @backingData(class: String!) on FIELD_DEFINITION

"@scope directive"
directive @scope(to: [String!]!) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION

"@inaccessible directive"
directive @inaccessible on FIELD_DEFINITION

"@idOf directive"
directive @idOf(type: String!) on FIELD_DEFINITION | INPUT_FIELD_DEFINITION | ARGUMENT_DEFINITION

"Marks an object type as a Relay Connection type"
directive @connection on OBJECT

"Marks an object type as a Relay Edge type"
directive @edge on OBJECT

"""Marks an object type as purely for organizing fields into a namespace under a root type"""
directive @namespaceType on OBJECT

"""Marks a field as resolving to the current execution parent object"""
directive @parent on FIELD_DEFINITION

"An RFC-3339 compliant Full Date Scalar"
scalar Date
"An arbitrary precision signed decimal"
scalar BigDecimal
"An arbitrary precision signed integer"
scalar BigInteger
"An 8-bit signed integer"
scalar Byte
"A 16-bit signed integer"
scalar Short
"A JSON scalar"
scalar JSON
"An RFC-3339 compliant Full Time Scalar"
scalar Time
"Custom scalar type for private fields"
scalar BackingData
"A slightly refined version of RFC-3339 compliant DateTime Scalar"
scalar DateTime
"Long type that serializes/deserializes to/from a string."
scalar Long

"""
Information about pagination in a connection.
Part of the Relay Connection specification.
"""
type PageInfo @scope(to: ["*"]) {
  "When paginating forwards, are there more items?"
  hasNextPage: Boolean!
  "When paginating backwards, are there more items?"
  hasPreviousPage: Boolean!
  "When paginating backwards, the cursor to continue."
  startCursor: String
  "When paginating forwards, the cursor to continue."
  endCursor: String
}

interface Node @scope(to: ["*"]) {
  id: ID!
}

extend type Query @scope(to: ["*"]) {
  "Fetches an object given its ID"
  node("The ID of an object" id: ID!): Node @resolver
  "Fetches objects given their IDs"
  nodes("The IDs of objects" ids: [ID!]!): [Node]! @resolver
}
"#;

/// [`DEFAULT_SDL`] parsed once. Definitions are cloned from here into the registries being built.
static DEFAULTS: LazyLock<TypeDefinitionRegistry> =
    LazyLock::new(|| TypeDefinitionRegistry::parse(DEFAULT_SDL, SDL_FILENAME).expect("the default schema parses"));

/// The scalars CortenQL supports on top of the GraphQL specification.
pub const DEFAULT_SCALARS: [&str; 10] =
    ["Date", "BigDecimal", "BigInteger", "Byte", "Short", "JSON", "Time", "BackingData", "DateTime", "Long"];

/// Whether a CortenQL schema may use this scalar without defining it.
pub fn is_default_scalar(name: &str) -> bool {
    GRAPHQL_SPECIFICATION_SCALARS.contains(&name) || DEFAULT_SCALARS.contains(&name)
}

/// When to add the `Node` interface or the `node` and `nodes` query fields.
///
/// Converts from `bool`: `true` is `Always` and `false` is `Never`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IncludeNodeSchema {
    /// Add it.
    Always,
    /// Leave it out.
    Never,
    /// Add it when either part is set to `Always`, or when an object or interface implements `Node` or has a
    /// field of that type.
    #[default]
    IfUsed,
}
impl From<bool> for IncludeNodeSchema {
    fn from(include: bool) -> Self {
        if include {
            Self::Always
        } else {
            Self::Never
        }
    }
}

/// Options of [`add_defaults`].
#[derive(Debug, Clone, Copy, Default)]
pub struct AddDefaults {
    /// When to add the `Node` interface.
    pub include_node_definition: IncludeNodeSchema,
    /// When to add `Query.node` and `Query.nodes`.
    pub include_node_queries: IncludeNodeSchema,
    /// Add `Mutation` and `Subscription` even when nothing extends them.
    pub force_add_root_types: bool,
    /// Keep definitions that already exist instead of rejecting them.
    pub allow_existing: bool,
}

/// Options of [`get_default_sdl`].
#[derive(Debug, Clone, Copy)]
pub struct DefaultSdlOptions {
    /// When to add the `Node` interface.
    pub include_node_definition: IncludeNodeSchema,
    /// When to add `Query.node` and `Query.nodes`.
    pub include_node_queries: IncludeNodeSchema,
    /// Whether to add `PageInfo`. An existing `PageInfo` is still checked when this is set.
    pub include_page_info: bool,
    /// Whether to add the root types and the `schema` definition. `Mutation` and `Subscription` are then
    /// added even when nothing extends them.
    pub include_root_types: bool,
}
impl Default for DefaultSdlOptions {
    fn default() -> Self {
        Self {
            include_node_definition: IncludeNodeSchema::IfUsed,
            include_node_queries: IncludeNodeSchema::IfUsed,
            include_page_info: true,
            include_root_types: true,
        }
    }
}

/// The default definitions as SDL, leaving out whatever `existing` already defines.
///
/// Directives and scalars are always part of it. With `existing`, a definition that is already there is
/// skipped. Fails with an `IllegalStateException` when an existing `PageInfo` is not an object type of the
/// Relay shape, or when a generated definition cannot be added.
pub fn get_default_sdl(
    options: DefaultSdlOptions,
    existing: Option<&TypeDefinitionRegistry>,
) -> Result<String, Throwable> {
    let mut building = TypeDefinitionRegistry::new();
    let empty = TypeDefinitionRegistry::new();
    let add = AddDefaults {
        include_node_definition: options.include_node_definition,
        include_node_queries: options.include_node_queries,
        force_add_root_types: options.include_root_types,
        allow_existing: existing.is_some(),
    };
    let mut builder = RegistryBuilder { building: &mut building, extant: existing.unwrap_or(&empty), options: add };
    builder.add_all(options.include_page_info, options.include_root_types)?;
    Ok(building.to_sdl())
}

/// Like [`get_default_sdl`], reading the existing definitions from files.
#[cfg(test)]
pub(crate) fn get_default_sdl_for_files<P: AsRef<std::path::Path>>(
    options: DefaultSdlOptions,
    files: &[P],
) -> Result<String, Throwable> {
    if files.is_empty() {
        return get_default_sdl(options, None);
    }
    get_default_sdl(options, Some(&TypeDefinitionRegistry::parse_files(files)?))
}

/// Adds the default definitions to `registry`.
///
/// Fails with an `IllegalStateException` when the registry already defines one of them and
/// `allow_existing` is not set: a default directive or scalar, `Node`, the `node` or `nodes` field, or a
/// root type. An existing `PageInfo` is accepted if it has the Relay fields. Root types are not added when
/// the registry has a `schema` definition.
pub fn add_defaults(registry: &mut TypeDefinitionRegistry, options: AddDefaults) -> Result<(), Throwable> {
    let extant = TypeDefinitionRegistry::new();
    RegistryBuilder { building: registry, extant: &extant, options }.add_all(true, true)
}

/// Looks definitions up in both registries and adds to `building`.
struct RegistryBuilder<'a> {
    building: &'a mut TypeDefinitionRegistry,
    extant: &'a TypeDefinitionRegistry,
    options: AddDefaults,
}

impl RegistryBuilder<'_> {
    /// Adds each group of defaults in turn: directives, scalars, `PageInfo`, the node fields, `Node`, then
    /// the root types.
    fn add_all(&mut self, include_page_info: bool, include_root_types: bool) -> Result<(), Throwable> {
        self.building.add_sources(DEFAULTS.sources());
        self.add_default_directives()?;
        self.add_standard_scalars()?;
        if include_page_info {
            self.add_page_info_type()?;
        }
        let (definition, queries) = (self.options.include_node_definition, self.options.include_node_queries);
        let used = definition == IncludeNodeSchema::Always
            || queries == IncludeNodeSchema::Always
            || references_node(self.building)
            || references_node(self.extant);
        let included = |include| include == IncludeNodeSchema::Always || include == IncludeNodeSchema::IfUsed && used;
        if included(queries) {
            self.add_node_query_fields()?;
        }
        if included(definition) {
            self.add_node_interface()?;
        }
        if include_root_types {
            self.add_root_types()?;
        }
        Ok(())
    }

    /// The base definition of a type in either registry.
    fn get_type(&self, name: &str) -> Option<&Definition> {
        self.building.get_type(name).or_else(|| self.extant.get_type(name))
    }

    /// Where a part of either registry is, for an error message.
    fn place(&self, span: Option<SourceSpan>) -> String {
        let place = |registry: &TypeDefinitionRegistry| at(span, registry.sources());
        match place(self.building) {
            place if !place.is_empty() => place,
            _ => place(self.extant),
        }
    }

    /// Whether either registry has an `extend type` for `name`.
    fn has_object_extensions(&self, name: &str) -> bool {
        [&*self.building, self.extant].iter().any(|r| r.object_type_extensions(name).next().is_some())
    }

    /// Copies the default definition of the type `name` into `building`.
    fn add_default_type(&mut self, name: &str) -> Result<(), Throwable> {
        self.building.add(DEFAULTS.get_type(name).expect("the default schema defines it").clone())
    }

    /// An existing definition is only acceptable with `allow_existing`.
    fn reject_unless_allowed(&self, message: impl FnOnce() -> String) -> Result<(), Throwable> {
        if self.options.allow_existing {
            Ok(())
        } else {
            Err(IllegalStateException(message()).into())
        }
    }

    /// Adds each default directive that neither registry defines. An existing one is an error unless allowed.
    fn add_default_directives(&mut self) -> Result<(), Throwable> {
        for directive in DefaultDirective::VALUES {
            let name = directive.directive_name();
            let registries = [&*self.building, self.extant];
            let existing = registries.into_iter().find_map(|r| Some((r, r.directive_definition(name)?)));
            if let Some((registry, definition)) = existing {
                self.reject_unless_allowed(|| {
                    let location = match registry.source_location(definition.location()) {
                        Some(l) => format!("{}:{}:{}", l.source_name.unwrap_or_default(), l.line, l.column),
                        None => "unknown".to_owned(),
                    };
                    format!(
                        "Core CortenQL directive @{name} cannot be redefined in user schemas \
                         (currently defined @ {location}). \
                         This directive is automatically provided by the framework."
                    )
                })?;
                continue;
            }
            let definition = DEFAULTS.directive_definition(name).expect("the default schema defines it");
            self.building.add(Definition::DirectiveDefinition(definition.clone()))?;
        }
        Ok(())
    }

    /// Adds each default scalar that neither registry defines. An existing one is an error unless allowed.
    fn add_standard_scalars(&mut self) -> Result<(), Throwable> {
        for name in DEFAULT_SCALARS {
            if let Some(existing) = self.get_type(name) {
                let place = self.place(existing.location());
                self.reject_unless_allowed(|| {
                    format!(
                        "Standard CortenQL scalar '{name}' cannot be redefined in user schemas{place}. \
                         This scalar is automatically provided by the framework."
                    )
                })?;
            } else {
                self.add_default_type(name)?;
            }
        }
        Ok(())
    }

    /// Adds `PageInfo`, or checks the shape of the one that exists.
    fn add_page_info_type(&mut self) -> Result<(), Throwable> {
        match self.get_type("PageInfo") {
            None => self.add_default_type("PageInfo"),
            Some(Definition::ObjectTypeDefinition(existing)) => validate_page_info_type(existing),
            Some(_) => Err(IllegalStateException::new("PageInfo must be an object type").into()),
        }
    }

    /// Adds the `Node` interface. An existing one is an error unless allowed.
    fn add_node_interface(&mut self) -> Result<(), Throwable> {
        let Some(existing) = self.get_type("Node") else { return self.add_default_type("Node") };
        let place = self.place(existing.location());
        self.reject_unless_allowed(|| {
            format!(
                "Node interface cannot be redefined in user schemas{place}. \
                 This interface is automatically provided by the framework."
            )
        })
    }

    /// Extends the query type with `node` and `nodes`. An existing field of either name, in its definition or an
    /// extension, is an error unless allowed.
    fn add_node_query_fields(&mut self) -> Result<(), Throwable> {
        let registries = [&*self.building, self.extant];
        // The schema can have a definition, or an extension of it, that calls the query type something else.
        let definitions = registries.into_iter().filter_map(TypeDefinitionRegistry::schema_definition);
        let extensions = registries.into_iter().flat_map(TypeDefinitionRegistry::schema_extensions);
        let operations = definitions.flat_map(|it| &it.root_operations);
        let query = operations
            .chain(extensions.flat_map(|it| &it.root_operations))
            .find(|it| it.0 == OperationType::Query)
            .map_or(name!("Query"), |it| it.1.clone());
        let definition = self.get_type(&query).and_then(Definition::as_object_type_definition);
        let extensions = registries.into_iter().flat_map(|registry| registry.object_type_extensions(&query));
        let mut fields = definition.into_iter().flat_map(|it| &it.fields).chain(extensions.flat_map(|it| &it.fields));
        let existing = fields.find(|field| field.name == "node" || field.name == "nodes").map(|field| field.location());
        drop(fields);
        if let Some(existing) = existing {
            let place = self.place(existing);
            return self.reject_unless_allowed(|| {
                format!(
                    "Node query fields (node/nodes) cannot be redefined in user schemas{place}. \
                     This extension is automatically provided by the framework."
                )
            });
        }
        let mut extension = DEFAULTS.object_type_extensions("Query").next().expect("the default schema has it").clone();
        if extension.name != query {
            extension.make_mut().name = query;
        }
        self.building.add(Definition::ObjectTypeExtension(extension))
    }

    /// Adds `Query`, `Mutation` and `Subscription` and a `schema` definition that wires the ones added.
    /// Does nothing when either registry already has a `schema` definition. `Query` is always added;
    /// the other two only when they have extensions, unless `force_add_root_types` is set.
    fn add_root_types(&mut self) -> Result<(), Throwable> {
        if self.building.schema_definition().is_some() || self.extant.schema_definition().is_some() {
            return Ok(());
        }
        let if_needed = !self.options.force_add_root_types;
        self.add_root_type("Query", false)?;
        let mut wiring = "query: Query".to_owned();
        if self.add_root_type("Mutation", if_needed)? {
            wiring += " mutation: Mutation";
        }
        if self.add_root_type("Subscription", if_needed)? {
            wiring += " subscription: Subscription";
        }
        self.building.parse_more(&format!("schema {{ {wiring} }}"), SDL_FILENAME)
    }

    /// Returns whether the type was added. Its extensions provide the fields, if there are any.
    fn add_root_type(&mut self, name: &str, if_needed: bool) -> Result<bool, Throwable> {
        if let Some(existing) = self.get_type(name) {
            let place = self.place(existing.location());
            self.reject_unless_allowed(|| {
                format!(
                    "Root type {name} cannot be manually defined in user schemas{place}. \
                     The framework automatically provides root types when {name} extensions are detected. \
                     Use 'extend type {name} {{ ... }}' instead of 'type {name} {{ ... }}'."
                )
            })?;
            return Ok(false);
        }
        let has_extensions = self.has_object_extensions(name);
        if if_needed && !has_extensions {
            return Ok(false);
        }
        let fields = if has_extensions {
            ""
        } else {
            r#" { _: String @deprecated(reason: "Dummy field to ensure root type is valid. Do not use.") }"#
        };
        self.building.parse_more(&format!(r#"type {name} @scope(to: ["*"]){fields}"#), SDL_FILENAME)?;
        Ok(true)
    }
}

/// Checks that `PageInfo` has the four Relay fields with their types, and no others. All problems are
/// reported together in one `IllegalStateException`.
fn validate_page_info_type(page_info: &ObjectTypeDefinition) -> Result<(), Throwable> {
    let mut errors = Vec::new();
    let expected = [
        ("hasNextPage", "Boolean", false),
        ("hasPreviousPage", "Boolean", false),
        ("startCursor", "String", true),
        ("endCursor", "String", true),
    ];
    for (name, expected_type, nullable) in expected {
        let Some(field) = page_info.fields.iter().find(|f| f.name == name) else {
            errors.push(format!("Missing required field '{name}'"));
            continue;
        };
        let (base_type, is_nullable) = match &field.ty {
            Type::Named(name) => (Some(name.as_str()), true),
            Type::NonNullNamed(name) => (Some(name.as_str()), false),
            Type::List(_) => (None, true),
            Type::NonNullList(_) => (None, false),
        };
        if base_type != Some(expected_type) {
            let found = base_type.unwrap_or("unknown");
            errors.push(format!("Field '{name}' must be of type {expected_type}, found: {found}"));
        }
        if !nullable && is_nullable {
            errors.push(format!("Field '{name}' must be non-nullable ({expected_type}!)"));
        }
    }
    let is_extra = |f: &&Node<FieldDefinition>| expected.iter().all(|(name, ..)| f.name != *name);
    let extra: Vec<String> = page_info.fields.iter().filter(is_extra).map(|f| format!("'{}'", f.name)).collect();
    if !extra.is_empty() {
        let extra = extra.join(", ");
        errors.push(format!("PageInfo type cannot have custom fields. Found extra fields: {extra}."));
    }
    if errors.is_empty() {
        return Ok(());
    }
    let mut message = "PageInfo type does not conform to Relay Connection specification:".to_owned();
    for error in errors {
        message += &format!("\n  - {error}");
    }
    Err(IllegalStateException(message).into())
}

/// Whether any object or interface implements `Node` or has a field of that type.
fn references_node(registry: &TypeDefinitionRegistry) -> bool {
    let check = |interfaces: &[Name], fields: &[Node<FieldDefinition>]| {
        interfaces.iter().any(|i| i == "Node") || fields.iter().any(|f| f.ty.inner_named_type() == "Node")
    };
    let extensions = registry.extension_definitions();
    registry.type_definitions().into_iter().chain(&extensions).any(|definition| match definition {
        Definition::ObjectTypeDefinition(d) => check(&d.implements_interfaces, &d.fields),
        Definition::InterfaceTypeDefinition(d) => check(&d.implements_interfaces, &d.fields),
        Definition::ObjectTypeExtension(d) => check(&d.implements_interfaces, &d.fields),
        Definition::InterfaceTypeExtension(d) => check(&d.implements_interfaces, &d.fields),
        _ => false,
    })
}
