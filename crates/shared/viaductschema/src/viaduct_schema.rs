//! A model of a GraphQL schema that remembers which extension and which file each part came from.
//!
//! A [`ViaductSchema`] is immutable and cheap to clone. Its parts are small handles that borrow from
//! it and can be copied. Two handles are equal if they stand for the same part of the same schema.
//! Upstream has a class for each kind of type; here there is one [`TypeDef`] with a kind.
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use apollo_compiler::ast::DirectiveLocation;
use apollo_compiler::collections::{IndexMap, IndexSet};
use vd_shared_errors::throwable::{IllegalArgumentException, IllegalStateException, Throwable};

use crate::literal::Literal;

/// An object, field or union member with this name is left out of the schema.
pub const VIADUCT_IGNORE_SYMBOL: &str = "VIADUCT_IGNORE";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TypeDefKind {
    Enum,
    Input,
    Interface,
    Scalar,
    Object,
    Union,
}
impl TypeDefKind {
    /// Enums and scalars.
    pub fn is_simple(self) -> bool {
        matches!(self, Self::Scalar | Self::Enum)
    }
    /// Objects, interfaces and unions.
    pub fn is_composite(self) -> bool {
        matches!(self, Self::Object | Self::Interface | Self::Union)
    }
    pub fn is_output(self) -> bool {
        self != Self::Input
    }
    /// Objects, interfaces and inputs, which have fields.
    pub fn is_record(self) -> bool {
        matches!(self, Self::Object | Self::Interface | Self::Input)
    }
    /// Objects and interfaces.
    pub fn is_output_record(self) -> bool {
        matches!(self, Self::Object | Self::Interface)
    }
}

/// The type of a field or an argument. Equal to another one with the same name and nullability.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TypeExpr {
    pub base_type: String,
    pub base_type_nullable: bool,
    /// For each list around the base type, from the outermost, whether it is nullable.
    pub list_nullable: Vec<bool>,
}
impl TypeExpr {
    /// The type itself, nullable and without lists.
    pub fn of(base_type: impl Into<String>) -> Self {
        Self { base_type: base_type.into(), base_type_nullable: true, list_nullable: vec![] }
    }
    pub fn is_list(&self) -> bool {
        !self.list_nullable.is_empty()
    }
    pub fn is_nullable(&self) -> bool {
        self.list_nullable.first().copied().unwrap_or(self.base_type_nullable)
    }
    pub fn list_depth(&self) -> usize {
        self.list_nullable.len()
    }
    /// The base type with its nullability.
    pub fn unwrap_lists(&self) -> Self {
        Self { list_nullable: vec![], ..self.clone() }
    }
    /// The type of the items. `None` if this is not a list.
    pub fn unwrap_list(&self) -> Option<Self> {
        let (_, inner) = self.list_nullable.split_first()?;
        Some(Self { list_nullable: inner.to_vec(), ..self.clone() })
    }
    pub fn nullable_at_depth(&self, depth: usize) -> Result<bool, IllegalArgumentException> {
        if depth > self.list_depth() {
            return Err(IllegalArgumentException::new("Failed requirement."));
        }
        Ok(self.list_nullable.get(depth).copied().unwrap_or(self.base_type_nullable))
    }
    /// One character for each list, from the outermost, and one for the base type: `?` if nullable,
    /// `!` if not.
    pub fn unparse_wrappers(&self) -> String {
        let all = self.list_nullable.iter().chain([&self.base_type_nullable]);
        all.map(|nullable| if *nullable { '?' } else { '!' }).collect()
    }
    /// The inverse of [`unparse_wrappers`](Self::unparse_wrappers).
    pub fn parse(wrappers: &str, base_type: impl Into<String>) -> Result<Self, IllegalArgumentException> {
        let parse = |c| match c {
            '?' => Ok(true),
            '!' => Ok(false),
            _ => Err(IllegalArgumentException::new(format!("Bad wrapper syntax ({wrappers})."))),
        };
        let mut nullable = wrappers.chars().map(parse).collect::<Result<Vec<_>, _>>()?;
        let Some(base_type_nullable) = nullable.pop() else {
            let message = format!("At least wrapper needed for basetype ({wrappers}).");
            return Err(IllegalArgumentException::new(message));
        };
        Ok(Self { base_type: base_type.into(), base_type_nullable, list_nullable: nullable })
    }
}
impl fmt::Display for TypeExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.unparse_wrappers(), self.base_type)
    }
}

/// A directive on a part of the schema. It has a value for every argument that the directive declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedDirective {
    pub name: String,
    pub arguments: IndexMap<String, Literal>,
}
impl fmt::Display for AppliedDirective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.name)?;
        let mut arguments: Vec<_> = self.arguments.iter().collect();
        if arguments.is_empty() {
            return Ok(());
        }
        arguments.sort_by_key(|(name, _)| *name);
        let arguments: Vec<_> = arguments.iter().map(|(name, value)| format!("{name}: {value}")).collect();
        write!(f, "({})", arguments.join(", "))
    }
}

// The data that schemas are made of. References to other types are names.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchemaData {
    pub types: IndexMap<String, TypeData>,
    pub directives: IndexMap<String, DirectiveData>,
    pub query_type: Option<String>,
    pub mutation_type: Option<String>,
    pub subscription_type: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct TypeData {
    pub name: String,
    pub kind: TypeDefKind,
    pub description: Option<String>,
    /// The first one is the definition of the type.
    pub extensions: Vec<ExtensionData>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExtensionData {
    pub applied_directives: Vec<AppliedDirective>,
    /// The name of the file.
    pub source_name: Option<String>,
    /// The interfaces that an object or an interface implements.
    pub supers: Vec<String>,
    pub fields: Vec<FieldData>,
    pub enum_values: Vec<EnumValueData>,
    pub union_members: Vec<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct FieldData {
    pub name: String,
    pub ty: TypeExpr,
    pub description: Option<String>,
    pub applied_directives: Vec<AppliedDirective>,
    pub default_value: Option<Literal>,
    pub args: Vec<ArgData>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct ArgData {
    pub name: String,
    pub ty: TypeExpr,
    pub description: Option<String>,
    pub applied_directives: Vec<AppliedDirective>,
    pub default_value: Option<Literal>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct EnumValueData {
    pub name: String,
    pub description: Option<String>,
    pub applied_directives: Vec<AppliedDirective>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DirectiveData {
    pub name: String,
    pub description: Option<String>,
    pub is_repeatable: bool,
    pub allowed_locations: Vec<DirectiveLocation>,
    pub source_name: Option<String>,
    pub args: Vec<ArgData>,
}

#[derive(Clone)]
pub struct ViaductSchema(Arc<Inner>);
struct Inner {
    data: SchemaData,
    /// The types that name an interface, and the members of a union.
    subtypes: IndexMap<String, IndexSet<String>>,
    /// The unions of each object.
    unions: IndexMap<String, IndexSet<String>>,
}
impl fmt::Debug for ViaductSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.types()).finish()
    }
}

impl ViaductSchema {
    /// Fails if a name refers to nothing, or to a type of the wrong kind.
    pub fn new(data: SchemaData) -> Result<Self, Throwable> {
        check_references(&data)?;
        let mut subtypes: IndexMap<String, IndexSet<String>> = IndexMap::default();
        let mut unions: IndexMap<String, IndexSet<String>> = IndexMap::default();
        for def in data.types.values() {
            for extension in &def.extensions {
                for parent in &extension.supers {
                    subtypes.entry(parent.clone()).or_default().insert(def.name.clone());
                }
                for member in &extension.union_members {
                    subtypes.entry(def.name.clone()).or_default().insert(member.clone());
                    unions.entry(member.clone()).or_default().insert(def.name.clone());
                }
            }
        }
        Ok(Self(Arc::new(Inner { data, subtypes, unions })))
    }
    /// A schema without any types.
    pub fn empty() -> Self {
        Self::new(SchemaData::default()).expect("has no references")
    }
    pub fn data(&self) -> &SchemaData {
        &self.0.data
    }

    pub fn types(&self) -> impl Iterator<Item = TypeDef<'_>> {
        self.0.data.types.values().map(|data| TypeDef { schema: self, data })
    }
    pub fn get_type(&self, name: &str) -> Option<TypeDef<'_>> {
        self.0.data.types.get(name).map(|data| TypeDef { schema: self, data })
    }
    /// For a name in this schema, which refers to a type.
    fn known_type(&self, name: &str) -> TypeDef<'_> {
        self.get_type(name).expect("references are checked")
    }
    pub fn directives(&self) -> impl Iterator<Item = Directive<'_>> {
        self.0.data.directives.values().map(|data| Directive { schema: self, data })
    }
    pub fn get_directive(&self, name: &str) -> Option<Directive<'_>> {
        self.0.data.directives.get(name).map(|data| Directive { schema: self, data })
    }
    pub fn query_type(&self) -> Option<TypeDef<'_>> {
        self.0.data.query_type.as_ref().map(|name| self.known_type(name))
    }
    pub fn mutation_type(&self) -> Option<TypeDef<'_>> {
        self.0.data.mutation_type.as_ref().map(|name| self.known_type(name))
    }
    pub fn subscription_type(&self) -> Option<TypeDef<'_>> {
        self.0.data.subscription_type.as_ref().map(|name| self.known_type(name))
    }
    /// Whether a root type has another name than the usual one.
    pub fn has_custom_schema(&self) -> bool {
        let data = self.data();
        let is_custom = |name: &Option<String>, usual| name.as_ref().is_some_and(|name| name != usual);
        is_custom(&data.query_type, "Query")
            || is_custom(&data.mutation_type, "Mutation")
            || is_custom(&data.subscription_type, "Subscription")
    }
    /// The type with the wrappers of [`TypeExpr::parse`]. Fails if there is no such type.
    pub fn to_type_expr(&self, wrappers: &str, base_type: &str) -> Result<TypeExpr, IllegalArgumentException> {
        if self.get_type(base_type).is_none() {
            return Err(IllegalArgumentException::new(format!("Type not found: {base_type}")));
        }
        TypeExpr::parse(wrappers, base_type)
    }
    /// Whether this is the same schema, and not just one with the same content.
    pub fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

fn check_references(data: &SchemaData) -> Result<(), Throwable> {
    let state = |message: String| Throwable::from(IllegalStateException::new(message));
    let argument = |message: String| Throwable::from(IllegalArgumentException::new(message));
    let kind_of = |name: &str| {
        data.types.get(name).map(|def| def.kind).ok_or_else(|| state(format!("Type not found: {name}")))
    };
    let check_kind = |names: &[String], kind, owner: &str| {
        names.iter().try_for_each(|name| match kind_of(name)? {
            actual if actual == kind => Ok(()),
            actual => Err(state(format!("{name} in {owner} is of kind {actual:?} instead of {kind:?}"))),
        })
    };
    let check_directives = |directives: &[AppliedDirective]| {
        let unknown = directives.iter().find(|applied| !data.directives.contains_key(&applied.name));
        unknown.map_or(Ok(()), |it| Err(state(format!("Directive @{} not found in schema.", it.name))))
    };
    let check_args = |args: &[ArgData]| {
        args.iter().try_for_each(|arg| {
            kind_of(&arg.ty.base_type)?;
            check_directives(&arg.applied_directives)
        })
    };
    for def in data.types.values() {
        if def.extensions.is_empty() {
            return Err(argument(format!("Types must have at least one extension ({}).", def.name)));
        }
        for extension in &def.extensions {
            check_directives(&extension.applied_directives)?;
            check_kind(&extension.supers, TypeDefKind::Interface, &def.name)?;
            check_kind(&extension.union_members, TypeDefKind::Object, &def.name)?;
            for field in &extension.fields {
                kind_of(&field.ty.base_type)?;
                check_directives(&field.applied_directives)?;
                check_args(&field.args)?;
            }
            extension.enum_values.iter().try_for_each(|value| check_directives(&value.applied_directives))?;
        }
    }
    data.directives.values().try_for_each(|directive| check_args(&directive.args))?;
    for (root, usual) in
        [(&data.query_type, "Query"), (&data.mutation_type, "Mutation"), (&data.subscription_type, "Subscription")]
    {
        let Some(name) = root else { continue };
        match data.types.get(name).map(|def| def.kind) {
            Some(TypeDefKind::Object) => {}
            Some(_) => return Err(argument(format!("{usual} type is not an object type."))),
            None => return Err(argument(format!("Type not found: {name}"))),
        }
    }
    Ok(())
}

/// What all named parts of a schema have.
pub trait Definition<'s>: Copy {
    fn name(self) -> &'s str;
    fn description(self) -> Option<&'s str>;
    /// For a type, those of all its extensions.
    fn applied_directives(self) -> Vec<&'s AppliedDirective>;
    /// The name of the file that has this definition. For a type, the file of its base definition.
    fn source_name(self) -> Option<&'s str>;
    fn describe(self) -> String;

    fn applied_directive(self, name: &str) -> Option<&'s AppliedDirective> {
        self.applied_directives().into_iter().find(|applied| applied.name == name)
    }
    fn has_applied_directive(self, name: &str) -> bool {
        self.applied_directive(name).is_some()
    }
}

/// Handles are equal if they borrow the same data.
macro_rules! handle {
    ($name:ident, $data:ident) => {
        impl<'s> $name<'s> {
            pub fn data(self) -> &'s $data {
                self.data
            }
        }
        impl PartialEq for $name<'_> {
            fn eq(&self, other: &Self) -> bool {
                std::ptr::eq(self.data, other.data)
            }
        }
        impl Eq for $name<'_> {}
        impl Hash for $name<'_> {
            fn hash<H: Hasher>(&self, state: &mut H) {
                std::ptr::from_ref(self.data).hash(state);
            }
        }
        impl fmt::Debug for $name<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.describe())
            }
        }
    };
}

#[derive(Clone, Copy)]
pub struct TypeDef<'s> {
    schema: &'s ViaductSchema,
    data: &'s TypeData,
}
handle!(TypeDef, TypeData);
impl<'s> TypeDef<'s> {
    pub fn schema(self) -> &'s ViaductSchema {
        self.schema
    }
    pub fn kind(self) -> TypeDefKind {
        self.data.kind
    }
    pub fn is_object(self) -> bool {
        self.data.kind == TypeDefKind::Object
    }
    pub fn is_interface(self) -> bool {
        self.data.kind == TypeDefKind::Interface
    }
    /// The definition of the type, followed by its extensions.
    pub fn extensions(self) -> impl Iterator<Item = Extension<'s>> {
        self.data.extensions.iter().map(move |data| Extension { def: self, data })
    }
    pub fn base(self) -> Extension<'s> {
        Extension { def: self, data: &self.data.extensions[0] }
    }
    /// The type itself, nullable.
    pub fn as_type_expr(self) -> TypeExpr {
        TypeExpr::of(self.name())
    }
    /// The objects that a value of this type can be. Empty for types that are not composite.
    pub fn possible_object_types(self) -> Vec<TypeDef<'s>> {
        if self.is_object() {
            return vec![self];
        }
        self.subtypes().filter(|def| def.is_object()).collect()
    }
    /// The objects and interfaces that name this interface, or the members of this union.
    fn subtypes(self) -> impl Iterator<Item = TypeDef<'s>> {
        let names = self.schema.0.subtypes.get(self.name());
        names.into_iter().flatten().map(move |name| self.schema.known_type(name))
    }
    /// The fields of an object, an interface or an input.
    pub fn fields(self) -> impl Iterator<Item = Field<'s>> {
        self.extensions().flat_map(Extension::fields)
    }
    pub fn field(self, name: &str) -> Option<Field<'s>> {
        self.fields().find(|field| field.name() == name)
    }
    /// The field at the end of a path through the types of fields.
    pub fn field_at(self, path: &[&str]) -> Result<Field<'s>, IllegalArgumentException> {
        let fail = |message: String| Err(IllegalArgumentException::new(message));
        let Some((first, rest)) = path.split_first() else {
            return fail("Path must have at least one member.".into());
        };
        let shown = format!("[{}]", path.join(", "));
        let Some(mut field) = self.field(first) else {
            return fail(format!("Missing path segment ({shown} @ 0)."));
        };
        for (i, name) in rest.iter().enumerate() {
            let record = field.base_type();
            if !record.kind().is_record() {
                return fail(format!("Non-record path segment ({shown} @ {i})."));
            }
            let Some(next) = record.field(name) else {
                return fail(format!("Missing path segment ({shown} @ {}).", i + 1));
            };
            field = next;
        }
        Ok(field)
    }
    pub fn enum_values(self) -> impl Iterator<Item = EnumValue<'s>> {
        self.extensions().flat_map(Extension::enum_values)
    }
    pub fn enum_value(self, name: &str) -> Option<EnumValue<'s>> {
        self.enum_values().find(|value| value.name() == name)
    }
    /// The interfaces that this object or interface names.
    pub fn supers(self) -> impl Iterator<Item = TypeDef<'s>> {
        self.extensions().flat_map(Extension::supers)
    }
    /// The unions that this object is in.
    pub fn unions(self) -> impl Iterator<Item = TypeDef<'s>> {
        let names = self.schema.0.unions.get(self.name());
        names.into_iter().flatten().map(move |name| self.schema.known_type(name))
    }
    /// Whether this is the interface `Node`, or implements it, directly or not.
    pub fn is_node(self) -> bool {
        let mut reached = vec![self];
        let mut next = 0;
        while let Some(def) = reached.get(next).copied() {
            if def.is_interface() && def.name() == "Node" {
                return true;
            }
            let new: Vec<_> = def.supers().filter(|parent| !reached.contains(parent)).collect();
            reached.extend(new);
            next += 1;
        }
        false
    }
}
impl<'s> Definition<'s> for TypeDef<'s> {
    fn name(self) -> &'s str {
        &self.data.name
    }
    fn description(self) -> Option<&'s str> {
        self.data.description.as_deref()
    }
    fn applied_directives(self) -> Vec<&'s AppliedDirective> {
        self.data.extensions.iter().flat_map(|extension| &extension.applied_directives).collect()
    }
    fn source_name(self) -> Option<&'s str> {
        self.base().source_name()
    }
    fn describe(self) -> String {
        format!("{:?}<{}>", self.kind(), self.name())
    }
}

/// The definition of a type, or an extension of it.
#[derive(Clone, Copy)]
pub struct Extension<'s> {
    def: TypeDef<'s>,
    data: &'s ExtensionData,
}
impl PartialEq for Extension<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.data, other.data)
    }
}
impl Eq for Extension<'_> {}
impl fmt::Debug for Extension<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Extension<{}>", self.def.name())
    }
}
impl<'s> Extension<'s> {
    pub fn def(self) -> TypeDef<'s> {
        self.def
    }
    /// Whether this is the definition of the type.
    pub fn is_base(self) -> bool {
        self == self.def.base()
    }
    pub fn applied_directives(self) -> &'s [AppliedDirective] {
        &self.data.applied_directives
    }
    pub fn has_applied_directive(self, name: &str) -> bool {
        self.data.applied_directives.iter().any(|applied| applied.name == name)
    }
    pub fn source_name(self) -> Option<&'s str> {
        self.data.source_name.as_deref()
    }
    pub fn supers(self) -> impl Iterator<Item = TypeDef<'s>> {
        self.data.supers.iter().map(move |name| self.def.schema.known_type(name))
    }
    pub fn fields(self) -> impl Iterator<Item = Field<'s>> {
        self.data.fields.iter().map(move |data| Field { extension: self, data })
    }
    pub fn enum_values(self) -> impl Iterator<Item = EnumValue<'s>> {
        self.data.enum_values.iter().map(move |data| EnumValue { extension: self, data })
    }
    pub fn union_members(self) -> impl Iterator<Item = TypeDef<'s>> {
        self.data.union_members.iter().map(move |name| self.def.schema.known_type(name))
    }
    /// The names of the fields, values or objects that this adds.
    pub fn member_names(self) -> Vec<&'s str> {
        let fields = self.fields().map(Field::name);
        fields.chain(self.enum_values().map(EnumValue::name)).chain(self.union_members().map(TypeDef::name)).collect()
    }
}

/// A field of an object, an interface or an input.
#[derive(Clone, Copy)]
pub struct Field<'s> {
    extension: Extension<'s>,
    data: &'s FieldData,
}
handle!(Field, FieldData);
impl<'s> Field<'s> {
    pub fn containing_def(self) -> TypeDef<'s> {
        self.extension.def
    }
    pub fn containing_extension(self) -> Extension<'s> {
        self.extension
    }
    pub fn ty(self) -> &'s TypeExpr {
        &self.data.ty
    }
    pub fn base_type(self) -> TypeDef<'s> {
        self.extension.def.schema.known_type(&self.data.ty.base_type)
    }
    /// In the order of the schema.
    pub fn args(self) -> impl Iterator<Item = Arg<'s>> {
        self.data.args.iter().map(move |data| Arg { owner: ArgOwner::Field(self), data })
    }
    pub fn has_args(self) -> bool {
        !self.data.args.is_empty()
    }
    /// Whether this has no arguments, and no type that implements it adds some either.
    pub fn never_has_args(self) -> bool {
        let mut subtypes = self.containing_def().subtypes();
        !self.has_args() && !subtypes.any(|it| it.field(self.name()).is_some_and(Field::has_args))
    }
    /// Whether an interface of the type has this field too.
    pub fn is_override(self) -> bool {
        self.containing_def().supers().any(|parent| parent.field(self.name()).is_some())
    }
    /// The default value that the schema declares.
    pub fn default_value(self) -> Option<&'s Literal> {
        self.data.default_value.as_ref()
    }
    /// The default value, or null for a nullable input field.
    pub fn effective_default_value(self) -> Option<&'s Literal> {
        let is_optional = self.ty().is_nullable() && !self.containing_def().kind().is_output();
        self.default_value().or(is_optional.then_some(&Literal::Null))
    }
    /// Like `Type.field`.
    pub fn coordinate(self) -> String {
        format!("{}.{}", self.containing_def().name(), self.name())
    }
}
impl<'s> Definition<'s> for Field<'s> {
    fn name(self) -> &'s str {
        &self.data.name
    }
    fn description(self) -> Option<&'s str> {
        self.data.description.as_deref()
    }
    fn applied_directives(self) -> Vec<&'s AppliedDirective> {
        self.data.applied_directives.iter().collect()
    }
    fn source_name(self) -> Option<&'s str> {
        self.extension.source_name()
    }
    fn describe(self) -> String {
        format!("Field<{}:{}>", self.name(), self.ty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgOwner<'s> {
    Field(Field<'s>),
    Directive(Directive<'s>),
}
/// An argument of a field or a directive.
#[derive(Clone, Copy)]
pub struct Arg<'s> {
    owner: ArgOwner<'s>,
    data: &'s ArgData,
}
handle!(Arg, ArgData);
impl<'s> Arg<'s> {
    pub fn owner(self) -> ArgOwner<'s> {
        self.owner
    }
    pub fn ty(self) -> &'s TypeExpr {
        &self.data.ty
    }
    pub fn base_type(self) -> TypeDef<'s> {
        Def::from(self).schema().known_type(&self.data.ty.base_type)
    }
    /// The default value that the schema declares.
    pub fn default_value(self) -> Option<&'s Literal> {
        self.data.default_value.as_ref()
    }
    /// The default value, or null if the argument is nullable.
    pub fn effective_default_value(self) -> Option<&'s Literal> {
        self.default_value().or(self.ty().is_nullable().then_some(&Literal::Null))
    }
}
impl<'s> Definition<'s> for Arg<'s> {
    fn name(self) -> &'s str {
        &self.data.name
    }
    fn description(self) -> Option<&'s str> {
        self.data.description.as_deref()
    }
    fn applied_directives(self) -> Vec<&'s AppliedDirective> {
        self.data.applied_directives.iter().collect()
    }
    fn source_name(self) -> Option<&'s str> {
        match self.owner {
            ArgOwner::Field(field) => field.source_name(),
            ArgOwner::Directive(directive) => directive.source_name(),
        }
    }
    fn describe(self) -> String {
        let (kind, owner) = match self.owner {
            ArgOwner::Field(field) => ("FieldArg", field.coordinate()),
            ArgOwner::Directive(directive) => ("DirectiveArg", directive.name().to_owned()),
        };
        format!("{kind}<{owner}.{}:{}>", self.name(), self.ty())
    }
}

#[derive(Clone, Copy)]
pub struct EnumValue<'s> {
    extension: Extension<'s>,
    data: &'s EnumValueData,
}
handle!(EnumValue, EnumValueData);
impl<'s> EnumValue<'s> {
    pub fn containing_def(self) -> TypeDef<'s> {
        self.extension.def
    }
    pub fn containing_extension(self) -> Extension<'s> {
        self.extension
    }
}
impl<'s> Definition<'s> for EnumValue<'s> {
    fn name(self) -> &'s str {
        &self.data.name
    }
    fn description(self) -> Option<&'s str> {
        self.data.description.as_deref()
    }
    fn applied_directives(self) -> Vec<&'s AppliedDirective> {
        self.data.applied_directives.iter().collect()
    }
    fn source_name(self) -> Option<&'s str> {
        self.extension.source_name()
    }
    fn describe(self) -> String {
        format!("EnumValue<{}>", self.name())
    }
}

#[derive(Clone, Copy)]
pub struct Directive<'s> {
    schema: &'s ViaductSchema,
    data: &'s DirectiveData,
}
handle!(Directive, DirectiveData);
impl<'s> Directive<'s> {
    pub fn schema(self) -> &'s ViaductSchema {
        self.schema
    }
    pub fn args(self) -> impl Iterator<Item = Arg<'s>> {
        self.data.args.iter().map(move |data| Arg { owner: ArgOwner::Directive(self), data })
    }
    pub fn allowed_locations(self) -> &'s [DirectiveLocation] {
        &self.data.allowed_locations
    }
    pub fn is_repeatable(self) -> bool {
        self.data.is_repeatable
    }
}
impl<'s> Definition<'s> for Directive<'s> {
    fn name(self) -> &'s str {
        &self.data.name
    }
    fn description(self) -> Option<&'s str> {
        self.data.description.as_deref()
    }
    /// GraphQL does not allow directives here.
    fn applied_directives(self) -> Vec<&'s AppliedDirective> {
        vec![]
    }
    fn source_name(self) -> Option<&'s str> {
        self.data.source_name.as_deref()
    }
    fn describe(self) -> String {
        let repeatable = if self.is_repeatable() { "repeatable on" } else { "" };
        let locations: Vec<_> = self.allowed_locations().iter().map(ToString::to_string).collect();
        format!("Directive<{}>[{repeatable} {}]", self.name(), locations.join("| "))
    }
}

/// Any named part of a schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Def<'s> {
    Type(TypeDef<'s>),
    Directive(Directive<'s>),
    Field(Field<'s>),
    EnumValue(EnumValue<'s>),
    Arg(Arg<'s>),
}
macro_rules! def_from {
    ($($name:ident = $part:ident),*) => {
        $(impl<'s> From<$part<'s>> for Def<'s> {
            fn from(part: $part<'s>) -> Self {
                Self::$name(part)
            }
        })*
        impl<'s> Definition<'s> for Def<'s> {
            fn name(self) -> &'s str {
                match self { $(Self::$name(part) => part.name()),* }
            }
            fn description(self) -> Option<&'s str> {
                match self { $(Self::$name(part) => part.description()),* }
            }
            fn applied_directives(self) -> Vec<&'s AppliedDirective> {
                match self { $(Self::$name(part) => part.applied_directives()),* }
            }
            fn source_name(self) -> Option<&'s str> {
                match self { $(Self::$name(part) => part.source_name()),* }
            }
            fn describe(self) -> String {
                match self { $(Self::$name(part) => part.describe()),* }
            }
        }
    };
}
def_from!(Type = TypeDef, Directive = Directive, Field = Field, EnumValue = EnumValue, Arg = Arg);
impl<'s> Def<'s> {
    pub fn schema(self) -> &'s ViaductSchema {
        match self {
            Self::Type(def) => def.schema,
            Self::Directive(directive) => directive.schema,
            Self::Field(field) => field.containing_def().schema,
            Self::EnumValue(value) => value.containing_def().schema,
            Self::Arg(arg) => match arg.owner {
                ArgOwner::Field(field) => field.containing_def().schema,
                ArgOwner::Directive(directive) => directive.schema,
            },
        }
    }
    /// The type or directive that this is a part of.
    pub fn top_level(self) -> Self {
        match self {
            Self::Type(_) | Self::Directive(_) => self,
            Self::Field(field) => field.containing_def().into(),
            Self::EnumValue(value) => value.containing_def().into(),
            Self::Arg(arg) => match arg.owner {
                ArgOwner::Field(field) => field.containing_def().into(),
                ArgOwner::Directive(directive) => directive.into(),
            },
        }
    }
}
