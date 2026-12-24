//! A test case as one serializable value: the schema, the data, how the resolvers behave, and the request.
//!
//! Nothing in a case is a closure or a text that has to be parsed, so a case can be shrunk, stored in the
//! corpus, and replayed by another program. Unknown fields are rejected, and a field that a later version adds
//! needs a default, so that old files keep their meaning.
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as JsonValue};

/// The variables of a request, or the arguments of a field.
pub type JsonMap = Map<String, JsonValue>;

/// A request together with everything that decides its response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// The schema of the service.
    pub schema: SchemaSpec,
    /// The truth about the data.
    pub world: World,
    /// The fields that have a resolver. A field of `Query` or `Mutation` always has one. If it is not listed, it
    /// gives the value of the world at once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolvers: Vec<ResolverSpec>,
    /// The object types whose objects are nodes: a field gives only a reference, and a resolver loads the data.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<NodeSpec>,
    /// Who may see what.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub checkers: Vec<CheckerSpec>,
    /// Plain data that does not behave like the world says.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data: Vec<DataSpec>,
    /// Whether resolvers give references to root fields that have the objects, instead of the objects.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_by_reference: bool,
    /// The events of the only field of `Subscription`, if there is one. Its resolver gives them, unless it fails.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<EventSpec>,
    /// The document, and which operation of it to run.
    pub operation: OperationSpec,
    /// The variables as the client sends them.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub variables: JsonMap,
}
impl Case {
    /// The case as a file of the corpus.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a case is always serializable") + "\n"
    }
    /// Reads a file of the corpus.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| error.to_string())
    }
    /// Whether the request is a subscription.
    pub fn is_subscription(&self) -> bool {
        self.operation.selected().is_some_and(|operation| operation.kind == OperationKind::Subscription)
    }
    /// The case in which the field of the subscription has the value of this event, as an ordinary field would.
    pub fn at_event(&self, event: &EventSpec) -> Self {
        let mut case = Self { events: Vec::new(), ..self.clone() };
        let root = ObjectId::root(SUBSCRIPTION);
        for object in case.world.objects.iter_mut().filter(|object| object.id == root) {
            object.fields.values_mut().for_each(|value| *value = event.value.clone());
        }
        for resolver in case.resolvers.iter_mut().filter(|resolver| resolver.type_name() == SUBSCRIPTION) {
            (resolver.result, resolver.timing) = (event.result.clone(), event.timing);
        }
        case
    }
}

// ---------------------------------------------------------------------------------------------- types

/// A reference to a type, such as `[Int!]!`. It is stored as that text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum TypeRef {
    /// A type by its name.
    Named(String),
    /// A list.
    List(Box<TypeRef>),
    /// A type that excludes null.
    NonNull(Box<TypeRef>),
}
impl TypeRef {
    /// A nullable type by its name.
    pub fn named(name: &str) -> Self {
        Self::Named(name.to_owned())
    }
    /// This type without null.
    pub fn non_null(self) -> Self {
        match self {
            Self::NonNull(_) => self,
            other => Self::NonNull(Box::new(other)),
        }
    }
    /// Whether null is excluded.
    pub fn is_non_null(&self) -> bool {
        matches!(self, Self::NonNull(_))
    }
    /// This type without its own `!`.
    pub fn nullable(&self) -> &Self {
        match self {
            Self::NonNull(inner) => inner,
            other => other,
        }
    }
    /// The name inside all lists.
    pub fn name(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::List(inner) | Self::NonNull(inner) => inner.name(),
        }
    }
}
impl fmt::Display for TypeRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Named(name) => f.write_str(name),
            Self::List(inner) => write!(f, "[{inner}]"),
            Self::NonNull(inner) => write!(f, "{inner}!"),
        }
    }
}
impl FromStr for TypeRef {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        if let Some(inner) = text.strip_suffix('!') {
            return match inner.parse()? {
                Self::NonNull(_) => Err(format!("two exclamation marks in {text}")),
                inner => Ok(Self::NonNull(Box::new(inner))),
            };
        }
        if let Some(inner) = text.strip_prefix('[') {
            let inner = inner.strip_suffix(']').ok_or_else(|| format!("no end of the list in {text}"))?;
            return Ok(Self::List(Box::new(inner.parse()?)));
        }
        let is_name = !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        is_name.then(|| Self::named(text)).ok_or_else(|| format!("{text:?} is not a type"))
    }
}
impl TryFrom<String> for TypeRef {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}
impl From<TypeRef> for String {
    fn from(ty: TypeRef) -> Self {
        ty.to_string()
    }
}

/// The types of a schema. The root types are called `Query`, `Mutation` and `Subscription`. The scalars
/// of the specification are not listed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemaSpec {
    /// In the order in which they are printed.
    pub types: Vec<TypeSpec>,
}
/// A type and its name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeSpec {
    /// The name of the type.
    pub name: String,
    /// What the type is.
    pub kind: TypeKind,
}
/// What a type is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TypeKind {
    /// An object type.
    Object {
        /// All interfaces, also those that another one implies.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        implements: Vec<String>,
        /// The fields.
        fields: Vec<FieldSpec>,
    },
    /// An interface.
    Interface {
        /// All interfaces, also those that another one implies.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        implements: Vec<String>,
        /// The fields.
        fields: Vec<FieldSpec>,
    },
    /// A union.
    Union {
        /// The names of object types.
        members: Vec<String>,
    },
    /// An enum.
    Enum {
        /// The names of the values.
        values: Vec<String>,
    },
    /// An input object.
    Input {
        /// Whether it has the directive `@oneOf`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        one_of: bool,
        /// The fields.
        fields: Vec<InputSpec>,
    },
}
/// A field of an object type or an interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSpec {
    /// The name of the field.
    pub name: String,
    /// The arguments.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<InputSpec>,
    /// The type of its value.
    pub ty: TypeRef,
}
/// An argument, or a field of an input object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSpec {
    /// The name.
    pub name: String,
    /// The type.
    pub ty: TypeRef,
    /// The value if none is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<InputValue>,
}

/// The name of the query type.
pub const QUERY: &str = "Query";
/// The name of the mutation type.
pub const MUTATION: &str = "Mutation";
/// The name of the subscription type.
pub const SUBSCRIPTION: &str = "Subscription";
/// Whether it is one of the types that operations begin with. Each of their fields has a resolver.
pub fn is_root(type_name: &str) -> bool {
    [QUERY, MUTATION, SUBSCRIPTION].contains(&type_name)
}

impl SchemaSpec {
    /// The type with this name.
    pub fn get(&self, name: &str) -> Option<&TypeKind> {
        self.types.iter().find(|ty| ty.name == name).map(|ty| &ty.kind)
    }
    /// The fields of an object type or an interface. Other types have none.
    pub fn fields(&self, type_name: &str) -> &[FieldSpec] {
        match self.get(type_name) {
            Some(TypeKind::Object { fields, .. } | TypeKind::Interface { fields, .. }) => fields,
            _ => &[],
        }
    }
    /// A field of an object type or an interface.
    pub fn field(&self, type_name: &str, field: &str) -> Option<&FieldSpec> {
        self.fields(type_name).iter().find(|definition| definition.name == field)
    }
    /// Whether the type is an object type.
    pub fn is_object(&self, name: &str) -> bool {
        matches!(self.get(name), Some(TypeKind::Object { .. }))
    }
    /// Whether a field of this type needs selections.
    pub fn is_composite(&self, name: &str) -> bool {
        matches!(self.get(name), Some(TypeKind::Object { .. } | TypeKind::Interface { .. } | TypeKind::Union { .. }))
    }
    /// The names of the object types.
    pub fn objects(&self) -> impl Iterator<Item = &str> {
        self.types.iter().filter(|ty| matches!(ty.kind, TypeKind::Object { .. })).map(|ty| ty.name.as_str())
    }
    /// The object types that a value of the type can have.
    pub fn possible_types(&self, name: &str) -> Vec<&str> {
        self.objects().filter(|object| self.is_possible(name, object)).collect()
    }
    /// Whether a value of the type can be of this object type.
    pub fn is_possible(&self, name: &str, object: &str) -> bool {
        let Some(TypeKind::Object { implements, .. }) = self.get(object) else { return false };
        match self.get(name) {
            Some(TypeKind::Object { .. }) => name == object,
            Some(TypeKind::Interface { .. }) => implements.iter().any(|interface| interface == name),
            Some(TypeKind::Union { members }) => members.iter().any(|member| member == object),
            _ => false,
        }
    }
    /// The schema as text.
    pub fn to_sdl(&self) -> String {
        let mut sdl = String::new();
        for ty in &self.types {
            let name = &ty.name;
            let implementing = |interfaces: &[String]| match interfaces {
                [] => String::new(),
                interfaces => format!(" implements {}", interfaces.join(" & ")),
            };
            let _ = match &ty.kind {
                TypeKind::Object { implements, fields } => {
                    writeln!(sdl, "type {name}{} {{\n{}}}", implementing(implements), print_fields(fields))
                }
                TypeKind::Interface { implements, fields } => {
                    writeln!(sdl, "interface {name}{} {{\n{}}}", implementing(implements), print_fields(fields))
                }
                TypeKind::Union { members } => writeln!(sdl, "union {name} = {}", members.join(" | ")),
                TypeKind::Enum { values } => writeln!(sdl, "enum {name} {{ {} }}", values.join(" ")),
                TypeKind::Input { one_of, fields } => {
                    let one_of = if *one_of { " @oneOf" } else { "" };
                    let fields: String = fields.iter().map(|field| format!("  {field}\n")).collect();
                    writeln!(sdl, "input {name}{one_of} {{\n{fields}}}")
                }
            };
        }
        sdl
    }
}
fn print_fields(fields: &[FieldSpec]) -> String {
    let print = |field: &FieldSpec| match &field.arguments[..] {
        [] => format!("  {}: {}\n", field.name, field.ty),
        arguments => format!("  {}({}): {}\n", field.name, join(arguments), field.ty),
    };
    fields.iter().map(print).collect()
}
fn join<T: ToString>(items: &[T]) -> String {
    items.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}
impl fmt::Display for InputSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name, self.ty)?;
        self.default.iter().try_for_each(|default| write!(f, " = {default}"))
    }
}

// ----------------------------------------------------------------------------------------------- data

/// Names an object of the world. The only object of a root type has the id [`ROOT`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectId {
    /// The name of its object type.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Unique among the objects of the type.
    pub id: String,
}
/// The id of the object of a root type.
pub const ROOT: &str = "root";
impl ObjectId {
    /// An object by its type and id.
    pub fn new(type_name: &str, id: &str) -> Self {
        Self { type_name: type_name.to_owned(), id: id.to_owned() }
    }
    /// The object of a root type.
    pub fn root(type_name: &str) -> Self {
        Self::new(type_name, ROOT)
    }
}
impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.type_name, self.id)
    }
}
/// The objects that exist, with all their fields. Their values conform to the schema. Objects can refer to each
/// other in cycles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    /// The objects, including one for each root type.
    pub objects: Vec<WorldObject>,
}
/// An object of the world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldObject {
    /// Its type and id.
    pub id: ObjectId,
    /// The values of all its fields.
    pub fields: BTreeMap<String, WorldValue>,
}
/// The value of a field of an object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WorldValue {
    /// No value.
    Null,
    /// A scalar, or the name of an enum value.
    Scalar(JsonValue),
    /// An object of the world.
    Object(ObjectId),
    /// A list.
    List(Vec<WorldValue>),
}
impl World {
    /// The object, if it exists.
    pub fn object(&self, id: &ObjectId) -> Option<&WorldObject> {
        self.objects.iter().find(|object| object.id == *id)
    }
    /// The first object of the type. A resolver that requires no selections cannot tell objects apart, so this is
    /// the one whose values it gives.
    pub fn first(&self, type_name: &str) -> Option<&WorldObject> {
        self.objects.iter().find(|object| object.id.type_name == type_name)
    }
}

// ------------------------------------------------------------------------------------------ behaviour

/// How the resolver of a field behaves. It is the same for all objects of the type, since a resolver only knows
/// its arguments and the selections it requires.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolverSpec {
    /// `Type.field`.
    pub coordinate: String,
    /// What it gives.
    pub result: Behaviour,
    /// When it gives it.
    #[serde(default, skip_serializing_if = "Timing::is_ready")]
    pub timing: Timing,
    /// What it reads first.
    #[serde(default, skip_serializing_if = "Requirement::is_empty")]
    pub requires: Requirement,
    /// Whether it accepts several calls at once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_batching: bool,
    /// Whether it gives only what is selected. It is told everything that is needed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_selective: bool,
}
impl ResolverSpec {
    /// The type of its object.
    pub fn type_name(&self) -> &str {
        self.coordinate.split('.').next().unwrap_or_default()
    }
}
/// An event of a subscription. The engine executes the operation again for each one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventSpec {
    /// The value that the world has for the field when it happens.
    pub value: WorldValue,
    /// What the event gives. A failure is the last event.
    pub result: Behaviour,
    /// When it comes, counted from the one before it.
    #[serde(default, skip_serializing_if = "Timing::is_ready")]
    pub timing: Timing,
}
/// What a resolver or a checker reads before it runs. It reads everything that it selects, in this order, and fails
/// with the first failure. The selections have no named fragments.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    /// Selections on its own object.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub object: Vec<Selection>,
    /// Selections on `Query`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub query: Vec<Selection>,
    /// The variables in both.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<RequiredVariable>,
}
impl Requirement {
    /// Whether nothing is read.
    pub fn is_empty(&self) -> bool {
        self.object.is_empty() && self.query.is_empty()
    }
}
/// A variable of required selections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequiredVariable {
    /// Its name.
    pub name: String,
    /// Its type, which is the one of the place that it comes from.
    pub ty: TypeRef,
    /// The argument of the field, or the response key in the required selections on the object, that has its value.
    pub from: VariableSource,
}
/// Where the value of a variable is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VariableSource {
    /// An argument of the field.
    Argument(String),
    /// A leaf that is selected on the object.
    Object(String),
}
/// How the resolver of a node type behaves. It gives the object of the world with the id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeSpec {
    /// The object type. Its objects have their id in the field `id`.
    pub type_name: String,
    /// The ids for which it fails.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// When it gives the object.
    #[serde(default, skip_serializing_if = "Timing::is_ready")]
    pub timing: Timing,
    /// Whether it accepts several ids at once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_batching: bool,
    /// Whether it gives only what is selected. It is told everything that is needed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_selective: bool,
}
/// How an access checker behaves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckerSpec {
    /// `Type.field`, or `Type` for all objects of the type.
    pub on: String,
    /// What it decides.
    pub denies: Denies,
    /// Whether a resolver can read what is denied.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_for_clients_only: bool,
    /// When it decides.
    #[serde(default, skip_serializing_if = "Timing::is_ready")]
    pub timing: Timing,
    /// What it reads first. It only has object selections, and no checker applies to them.
    #[serde(default, skip_serializing_if = "Requirement::is_empty")]
    pub requires: Requirement,
}
/// When a checker denies access.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Denies {
    /// Never.
    Nothing,
    /// Always.
    Everything,
    /// For half of the arguments and data that it can read.
    Some,
}
/// How a field without resolver behaves when the engine reads it from one object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataSpec {
    /// The object that is read.
    pub object: ObjectId,
    /// The name of the field.
    pub field: String,
    /// What the engine gets. Plain data never gives a [`Behaviour::Digest`], since it does not see arguments.
    pub result: Behaviour,
    /// When the engine gets it.
    #[serde(default, skip_serializing_if = "Timing::is_ready")]
    pub timing: Timing,
}
/// What a resolver or an object gives for a field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Behaviour {
    /// The value of the world. For a resolver without required selections it is the one of [`World::first`]. What
    /// another one read decides which object of its type it uses.
    World,
    /// For a field of type `String` or `ID`: a text that contains all that the resolver got from the engine.
    Digest,
    /// Null, also where the schema excludes it.
    Null,
    /// The value of the world with a null in place of one item of a list. The indexes lead through nested lists.
    /// Without that item it is the same as [`Behaviour::World`].
    NullItem(Vec<usize>),
    /// The value of the world with something in one place that its type does not allow: something of another kind, or
    /// an object of a type that is not possible. The indexes are as for [`Behaviour::NullItem`].
    Raw {
        /// Where it is.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        at: Vec<usize>,
        /// What is there.
        value: WorldValue,
    },
    /// A failure with a message.
    Fail(String),
}
/// When a value is there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Timing {
    /// At once.
    #[default]
    Ready,
    /// After giving up the thread this many times.
    Yields(u8),
    /// After this many milliseconds of virtual time.
    Ticks(u8),
}
impl Timing {
    /// Whether nothing has to be waited for.
    pub fn is_ready(&self) -> bool {
        *self == Self::Ready
    }
}

// ------------------------------------------------------------------------------------------ operation

/// A document, and which operation of it to run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationSpec {
    /// The operations, in the order in which they are printed.
    pub operations: Vec<OperationDefinition>,
    /// The fragments. They are printed after the operations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fragments: Vec<FragmentDefinition>,
    /// The `operationName` of the request. Required if there are several operations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_name: Option<String>,
}
/// Whether an operation reads, writes or listens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationKind {
    /// `query`
    Query,
    /// `mutation`
    Mutation,
    /// `subscription`
    Subscription,
}
impl OperationKind {
    /// The root type.
    pub fn type_name(self) -> &'static str {
        match self {
            Self::Query => QUERY,
            Self::Mutation => MUTATION,
            Self::Subscription => SUBSCRIPTION,
        }
    }
}
/// An operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationDefinition {
    /// Whether it is a query, a mutation or a subscription.
    pub kind: OperationKind,
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The variables it declares.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<InputSpec>,
    /// What it selects on the root type.
    pub selections: Vec<Selection>,
}
/// A named fragment.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FragmentDefinition {
    /// Its name.
    pub name: String,
    /// The type condition.
    pub on: String,
    /// What it selects on that type.
    pub selections: Vec<Selection>,
}
/// A selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Selection {
    /// A field.
    Field(FieldSelection),
    /// `...Name`
    Spread {
        /// The name of the fragment.
        fragment: String,
        /// `@skip` and `@include`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        conditions: Vec<Condition>,
    },
    /// `... on Type { }` or `... { }`
    Inline {
        /// The type condition.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on: Option<String>,
        /// `@skip` and `@include`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        conditions: Vec<Condition>,
        /// What it selects.
        selections: Vec<Selection>,
    },
}
/// A selected field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldSelection {
    /// The key in the response, if it is not the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// The name of the field, or `__typename`.
    pub name: String,
    /// The arguments in the order in which they are printed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<(String, InputValue)>,
    /// `@skip` and `@include`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    /// What is selected on its value. Empty for a leaf.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selections: Vec<Selection>,
}
impl FieldSelection {
    /// The key in the response.
    pub fn key(&self) -> &str {
        self.alias.as_ref().unwrap_or(&self.name)
    }
}
/// `@skip(if: …)` or `@include(if: …)`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    /// Whether it is `@skip` or `@include`.
    pub kind: ConditionKind,
    /// A boolean or a variable.
    pub value: InputValue,
}
/// Whether a condition leaves out a selection if it is true or if it is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConditionKind {
    /// `@skip`
    Skip,
    /// `@include`
    Include,
}
/// A value in a document or a schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InputValue {
    /// `null`
    Null,
    /// An integer.
    Int(i32),
    /// A number as it is written, which has more digits than the other two can hold.
    Number(String),
    /// A finite number with a fraction.
    Float(f64),
    /// A string.
    String(String),
    /// A boolean.
    Boolean(bool),
    /// An enum value.
    Enum(String),
    /// A list.
    List(Vec<InputValue>),
    /// An input object.
    Object(Vec<(String, InputValue)>),
    /// A variable.
    Variable(String),
}
impl InputValue {
    /// Calls the function with the name of every variable in the value.
    pub fn variables(&self, found: &mut impl FnMut(&str)) {
        match self {
            Self::Variable(name) => found(name),
            Self::List(items) => items.iter().for_each(|item| item.variables(found)),
            Self::Object(fields) => fields.iter().for_each(|(_, value)| value.variables(found)),
            _ => {}
        }
    }
}
impl fmt::Display for InputValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Int(value) => write!(f, "{value}"),
            Self::Number(text) => f.write_str(text),
            Self::Float(value) => write!(f, "{value:?}"),
            // The escapes of JSON are also escapes of GraphQL.
            Self::String(value) => write!(f, "{}", JsonValue::from(value.as_str())),
            Self::Boolean(value) => write!(f, "{value}"),
            Self::Enum(value) => f.write_str(value),
            Self::List(items) => write!(f, "[{}]", join(items)),
            Self::Object(fields) => write!(f, "{{{}}}", print_arguments(fields)),
            Self::Variable(name) => write!(f, "${name}"),
        }
    }
}
/// Arguments as they are in a document.
pub(crate) fn print_arguments(arguments: &[(String, InputValue)]) -> String {
    arguments.iter().map(|(name, value)| format!("{name}: {value}")).collect::<Vec<_>>().join(", ")
}

impl OperationSpec {
    /// The operation to run, as the specification's `GetOperation` finds it.
    pub fn selected(&self) -> Option<&OperationDefinition> {
        match (&self.operation_name, &self.operations[..]) {
            (None, [only]) => Some(only),
            (None, _) => None,
            (name, operations) => operations.iter().find(|operation| operation.name == *name),
        }
    }
    /// A document for selections that stand alone.
    pub fn print(selections: &[Selection]) -> String {
        let mut text = String::new();
        print_selections(selections, 1, &mut text);
        text
    }
    /// The fragment with this name.
    pub fn fragment(&self, name: &str) -> Option<&FragmentDefinition> {
        self.fragments.iter().find(|fragment| fragment.name == name)
    }
    /// The document as text.
    pub fn to_document(&self) -> String {
        let mut text = String::new();
        for operation in &self.operations {
            let kind = operation.kind.type_name().to_lowercase();
            let name = operation.name.as_ref().map(|name| format!(" {name}")).unwrap_or_default();
            let variables: Vec<_> = operation.variables.iter().map(|variable| format!("${variable}")).collect();
            let variables = if variables.is_empty() { String::new() } else { format!("({})", variables.join(", ")) };
            let _ = writeln!(text, "{kind}{name}{variables} {{");
            print_selections(&operation.selections, 1, &mut text);
            text.push_str("}\n");
        }
        for fragment in &self.fragments {
            let _ = writeln!(text, "fragment {} on {} {{", fragment.name, fragment.on);
            print_selections(&fragment.selections, 1, &mut text);
            text.push_str("}\n");
        }
        text
    }
}
fn print_conditions(conditions: &[Condition]) -> String {
    let print = |condition: &Condition| {
        let name = if condition.kind == ConditionKind::Skip { "skip" } else { "include" };
        format!(" @{name}(if: {})", condition.value)
    };
    conditions.iter().map(print).collect()
}
fn print_selections(selections: &[Selection], depth: usize, text: &mut String) {
    let indent = "  ".repeat(depth);
    for selection in selections {
        let (head, below) = match selection {
            Selection::Field(field) => {
                let alias = field.alias.as_ref().map(|alias| format!("{alias}: ")).unwrap_or_default();
                let arguments = match &field.arguments[..] {
                    [] => String::new(),
                    arguments => format!("({})", print_arguments(arguments)),
                };
                let conditions = print_conditions(&field.conditions);
                (format!("{alias}{}{arguments}{conditions}", field.name), &field.selections[..])
            }
            Selection::Spread { fragment, conditions } => {
                (format!("...{fragment}{}", print_conditions(conditions)), &[][..])
            }
            Selection::Inline { on, conditions, selections } => {
                let on = on.as_ref().map(|on| format!(" on {on}")).unwrap_or_default();
                (format!("...{on}{}", print_conditions(conditions)), &selections[..])
            }
        };
        let _ = write!(text, "{indent}{head}");
        if !below.is_empty() {
            text.push_str(" {\n");
            print_selections(below, depth + 1, text);
            let _ = write!(text, "{indent}}}");
        }
        text.push('\n');
    }
}
