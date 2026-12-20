//! Writes a schema as GraphQL syntax.
//!
//! This is the way back from a `CortenQLSchema` to a document or SDL text, the inverse of
//! `type_definition_registry_decoder`. It adds `to_document` and `to_sdl` to the schema.
use apollo_compiler::ast::{
    self, Definition as Syntax, Document, FloatValue, InputValueDefinition, IntValue, OperationType, Type, Value,
};
use apollo_compiler::{name, Name, Node};

use crate::schema::cortenql_schema::{
    AppliedDirective, Arg, CortenQLSchema, Definition, Directive, EnumValue, Extension, Field, TypeDef, TypeDefKind,
    TypeExpr, CORTENQL_IGNORE_SYMBOL,
};
use crate::schema::literal::Literal;

/// Options of [`CortenQLSchema::to_document`] and [`CortenQLSchema::to_sdl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DocumentOptions {
    /// Gives objects, interfaces and unions a member named `CORTENQL_IGNORE`. GraphQL does not allow
    /// them to be empty, and [`CortenQLSchema`] leaves this member out when it reads the document.
    pub add_stubs: bool,
    /// Writes one definition for each type, and no extensions.
    pub merge_extensions: bool,
}

impl CortenQLSchema {
    /// Has a `schema` definition only if the root types do not follow from the names of the types.
    /// The names of the source files are lost.
    ///
    /// After the `schema` definition come the types, in the order of the schema, each followed by its
    /// non-empty extensions. Directive definitions come last.
    pub fn to_document(&self, options: DocumentOptions) -> Document {
        let mut document = Document::new();
        document.definitions.extend(self.schema_definition());
        for def in self.types() {
            let extensions: Vec<_> = def.extensions().collect();
            if options.merge_extensions {
                document.definitions.push(definition(def, &extensions, options));
                continue;
            }
            document.definitions.push(definition(def, &extensions[..1], options));
            let others = extensions[1..].iter().filter(|it| !is_empty(**it));
            document.definitions.extend(others.map(|it| extension(*it)));
        }
        if options.add_stubs {
            let fields = vec![stub_field()];
            let name = Name::new_static_unchecked(CORTENQL_IGNORE_SYMBOL);
            let stub = ast::ObjectTypeDefinition {
                description: None,
                name,
                implements_interfaces: vec![],
                directives: Default::default(),
                fields,
            };
            document.definitions.push(Syntax::ObjectTypeDefinition(stub.into()));
        }
        document.definitions.extend(self.directives().map(directive));
        document
    }
    /// The schema as SDL text. See [`CortenQLSchema::to_document`].
    pub fn to_sdl(&self, options: DocumentOptions) -> String {
        self.to_document(options).to_string()
    }

    fn schema_definition(&self) -> Option<Syntax> {
        let roots = [
            (OperationType::Query, "Query", self.query_type()),
            (OperationType::Mutation, "Mutation", self.mutation_type()),
            (OperationType::Subscription, "Subscription", self.subscription_type()),
        ];
        let is_usual = roots.iter().all(|(_, usual, def)| *def == self.get_type(usual));
        let declared = roots.iter().filter_map(|(operation, _, def)| Some((*operation, (*def)?)));
        let root_operations: Vec<_> = declared.map(|(it, def)| (it, to_name(def.name())).into()).collect();
        // A definition without root types is not valid.
        (!is_usual && !root_operations.is_empty()).then(|| {
            let directives = Default::default();
            Syntax::SchemaDefinition(ast::SchemaDefinition { description: None, directives, root_operations }.into())
        })
    }
}

/// Names in a schema were parsed as names before.
fn to_name(name: &str) -> Name {
    Name::new_unchecked(name)
}
fn description_of<'s>(def: impl Definition<'s>) -> Option<Node<str>> {
    def.description().map(Into::into)
}
fn is_empty(extension: Extension<'_>) -> bool {
    extension.member_names().is_empty()
        && extension.applied_directives().is_empty()
        && extension.supers().next().is_none()
}
fn stub_field() -> Node<ast::FieldDefinition> {
    let name = Name::new_static_unchecked(CORTENQL_IGNORE_SYMBOL);
    let ty = Type::Named(name!("String"));
    ast::FieldDefinition { description: None, name, arguments: vec![], ty, directives: Default::default() }.into()
}

/// What several extensions of a type add together.
struct Parts {
    directives: ast::DirectiveList,
    supers: Vec<Name>,
    fields: Vec<Node<ast::FieldDefinition>>,
    input_fields: Vec<Node<InputValueDefinition>>,
    values: Vec<Node<ast::EnumValueDefinition>>,
    members: Vec<Name>,
}
impl Parts {
    fn of(def: TypeDef<'_>, extensions: &[Extension<'_>]) -> Self {
        let all = || extensions.iter().copied();
        let is_input = def.kind() == TypeDefKind::Input;
        let fields = || all().flat_map(Extension::fields);
        Self {
            directives: all().flat_map(|it| it.applied_directives()).map(|it| applied(def.schema(), it)).collect(),
            supers: all().flat_map(Extension::supers).map(|it| to_name(it.name())).collect(),
            fields: fields().filter(|_| !is_input).map(output_field).collect(),
            input_fields: fields().filter(|_| is_input).map(input_field).collect(),
            values: all().flat_map(Extension::enum_values).map(enum_value).collect(),
            members: all().flat_map(Extension::union_members).map(|it| to_name(it.name())).collect(),
        }
    }
}

fn definition(def: TypeDef<'_>, extensions: &[Extension<'_>], options: DocumentOptions) -> Syntax {
    let (description, name) = (description_of(def), to_name(def.name()));
    let Parts { directives, supers: implements_interfaces, mut fields, input_fields, values, mut members } =
        Parts::of(def, extensions);
    if options.add_stubs {
        fields.push(stub_field());
        members.push(Name::new_static_unchecked(CORTENQL_IGNORE_SYMBOL));
    }
    match def.kind() {
        TypeDefKind::Scalar => {
            Syntax::ScalarTypeDefinition(ast::ScalarTypeDefinition { description, name, directives }.into())
        }
        TypeDefKind::Object => Syntax::ObjectTypeDefinition(
            ast::ObjectTypeDefinition { description, name, implements_interfaces, directives, fields }.into(),
        ),
        TypeDefKind::Interface => Syntax::InterfaceTypeDefinition(
            ast::InterfaceTypeDefinition { description, name, implements_interfaces, directives, fields }.into(),
        ),
        TypeDefKind::Union => {
            Syntax::UnionTypeDefinition(ast::UnionTypeDefinition { description, name, directives, members }.into())
        }
        TypeDefKind::Enum => {
            Syntax::EnumTypeDefinition(ast::EnumTypeDefinition { description, name, directives, values }.into())
        }
        TypeDefKind::Input => Syntax::InputObjectTypeDefinition(
            ast::InputObjectTypeDefinition { description, name, directives, fields: input_fields }.into(),
        ),
    }
}
fn extension(extension: Extension<'_>) -> Syntax {
    let name = to_name(extension.def().name());
    let Parts { directives, supers: implements_interfaces, fields, input_fields, values, members } =
        Parts::of(extension.def(), &[extension]);
    match extension.def().kind() {
        TypeDefKind::Scalar => Syntax::ScalarTypeExtension(ast::ScalarTypeExtension { name, directives }.into()),
        TypeDefKind::Object => Syntax::ObjectTypeExtension(
            ast::ObjectTypeExtension { name, implements_interfaces, directives, fields }.into(),
        ),
        TypeDefKind::Interface => Syntax::InterfaceTypeExtension(
            ast::InterfaceTypeExtension { name, implements_interfaces, directives, fields }.into(),
        ),
        TypeDefKind::Union => Syntax::UnionTypeExtension(ast::UnionTypeExtension { name, directives, members }.into()),
        TypeDefKind::Enum => Syntax::EnumTypeExtension(ast::EnumTypeExtension { name, directives, values }.into()),
        TypeDefKind::Input => Syntax::InputObjectTypeExtension(
            ast::InputObjectTypeExtension { name, directives, fields: input_fields }.into(),
        ),
    }
}

fn applied_to<'s>(schema: &CortenQLSchema, def: impl Definition<'s>) -> ast::DirectiveList {
    def.applied_directives().into_iter().map(|it| applied(schema, it)).collect()
}
/// A null that was not written has no default value that it could replace, so it is left out.
fn applied(schema: &CortenQLSchema, applied: &AppliedDirective) -> Node<ast::Directive> {
    let definition = schema.get_directive(&applied.name);
    let has_default = |name: &str| {
        let mut args = definition.into_iter().flat_map(Directive::args);
        args.any(|arg| arg.name() == name && arg.default_value().is_some())
    };
    let given = applied.arguments.iter().filter(|(name, value)| **value != Literal::Null || has_default(name));
    let arguments = given.map(|(name, it)| ast::Argument { name: to_name(name), value: value(it) }.into());
    ast::Directive { name: to_name(&applied.name), arguments: arguments.collect() }.into()
}
fn output_field(field: Field<'_>) -> Node<ast::FieldDefinition> {
    let definition = ast::FieldDefinition {
        description: description_of(field),
        name: to_name(field.name()),
        arguments: field.args().map(arg).collect(),
        ty: type_of(field.ty()),
        directives: applied_to(field.containing_def().schema(), field),
    };
    definition.into()
}
fn input_field(field: Field<'_>) -> Node<InputValueDefinition> {
    let definition = InputValueDefinition {
        description: description_of(field),
        name: to_name(field.name()),
        ty: type_of(field.ty()).into(),
        default_value: field.default_value().map(value),
        directives: applied_to(field.containing_def().schema(), field),
    };
    definition.into()
}
fn arg(arg: Arg<'_>) -> Node<InputValueDefinition> {
    let definition = InputValueDefinition {
        description: description_of(arg),
        name: to_name(arg.name()),
        ty: type_of(arg.ty()).into(),
        default_value: arg.default_value().map(value),
        directives: applied_to(arg.base_type().schema(), arg),
    };
    definition.into()
}
fn enum_value(value: EnumValue<'_>) -> Node<ast::EnumValueDefinition> {
    let definition = ast::EnumValueDefinition {
        description: description_of(value),
        value: to_name(value.name()),
        directives: applied_to(value.containing_def().schema(), value),
    };
    definition.into()
}
fn directive(directive: Directive<'_>) -> Syntax {
    let definition = ast::DirectiveDefinition {
        description: description_of(directive),
        name: to_name(directive.name()),
        arguments: directive.args().map(arg).collect(),
        repeatable: directive.is_repeatable(),
        locations: directive.allowed_locations().to_vec(),
    };
    Syntax::DirectiveDefinition(definition.into())
}

fn type_of(ty: &TypeExpr) -> Type {
    let nullable = |ty: Type, is_nullable: bool| if is_nullable { ty } else { ty.non_null() };
    let base = nullable(Type::Named(to_name(&ty.base_type)), ty.base_type_nullable);
    ty.list_nullable.iter().rev().fold(base, |item, is_nullable| nullable(item.list(), *is_nullable))
}
fn value(literal: &Literal) -> Node<Value> {
    let value = match literal {
        Literal::Null => Value::Null,
        Literal::Boolean(it) => Value::Boolean(*it),
        Literal::String(text) => Value::String(text.clone()),
        Literal::Int(number) => Value::Int(IntValue::new_parsed(number.as_str())),
        Literal::Float(number) => Value::Float(FloatValue::new_parsed(number.as_str())),
        Literal::Enum(name) => Value::Enum(to_name(name.as_str())),
        Literal::List(items) => Value::List(items.iter().map(value).collect()),
        Literal::Object(fields) => Value::Object(fields.iter().map(|(name, it)| (to_name(name), value(it))).collect()),
    };
    value.into()
}
