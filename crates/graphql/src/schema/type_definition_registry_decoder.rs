//! Makes a [`CortenQLSchema`] from parsed SDL.
use std::sync::LazyLock;

use apollo_compiler::ast::{
    self, Definition, DirectiveList, FieldDefinition, InputValueDefinition, OperationType, Type,
};
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalStateException, Throwable};

use crate::schema::cortenql_schema::{
    AppliedDirective, ArgData, CortenQLSchema, DirectiveData, EnumValueData, ExtensionData, FieldData, SchemaData,
    TypeData, TypeDefKind, TypeExpr, CORTENQL_IGNORE_SYMBOL,
};
use crate::schema::literal::Literal;
use crate::type_definition_registry::TypeDefinitionRegistry;

/// Every schema has these.
static STANDARD_DIRECTIVES: LazyLock<TypeDefinitionRegistry> = LazyLock::new(|| {
    let sdl = r#"
        directive @deprecated(reason: String! = "No longer supported")
            on FIELD_DEFINITION | ARGUMENT_DEFINITION | INPUT_FIELD_DEFINITION | ENUM_VALUE
        directive @specifiedBy(url: String!) on SCALAR
        directive @oneOf on INPUT_OBJECT
    "#;
    TypeDefinitionRegistry::parse(sdl, "standard directives").expect("the standard directives parse")
});

impl CortenQLSchema {
    /// The registry is not validated, but names in it must refer to something. The root types are those
    /// of the `schema` definition, or else the types with the usual names.
    pub fn from_type_definition_registry(registry: &TypeDefinitionRegistry) -> Result<Self, Throwable> {
        Decoder { registry }.decode()
    }
}

struct Decoder<'a> {
    registry: &'a TypeDefinitionRegistry,
}
impl Decoder<'_> {
    fn decode(&self) -> Result<CortenQLSchema, Throwable> {
        let mut types = IndexMap::default();
        for definition in self.registry.type_definitions() {
            let Some((kind, name, description)) = header_of(definition) else { continue };
            if name == CORTENQL_IGNORE_SYMBOL {
                continue;
            }
            let all = std::iter::once(definition).chain(self.registry.type_extensions(name));
            let extensions = all.map(|it| self.extension(it)).collect::<Result<_, _>>()?;
            let description = description.as_ref().map(ToString::to_string);
            types.insert(name.to_string(), TypeData { name: name.to_string(), kind, description, extensions });
        }
        let is_missing = |it: &&Node<ast::DirectiveDefinition>| self.registry.directive_definition(&it.name).is_none();
        let standard = STANDARD_DIRECTIVES.directive_definitions().filter(is_missing);
        let directives = self.registry.directive_definitions().chain(standard);
        let directives = directives.map(|it| Ok((it.name.to_string(), self.directive(it)?)));
        let directives = directives.collect::<Result<IndexMap<_, _>, Throwable>>()?;
        let root = |operation, usual: &str| {
            // Without a definition of the schema, the types with the usual names are the root types.
            let Some(definition) = self.registry.schema_definition() else {
                return types.contains_key(usual).then(|| usual.to_owned());
            };
            let extensions = self.registry.schema_extensions().iter().flat_map(|it| &it.root_operations);
            let mut operations = definition.root_operations.iter().chain(extensions);
            operations.find(|it| it.0 == operation).map(|it| it.1.to_string())
        };
        CortenQLSchema::new(SchemaData {
            query_type: root(OperationType::Query, "Query"),
            mutation_type: root(OperationType::Mutation, "Mutation"),
            subscription_type: root(OperationType::Subscription, "Subscription"),
            types,
            directives,
        })
    }

    fn extension(&self, definition: &Definition) -> Result<ExtensionData, Throwable> {
        let source_name = self.registry.source_location(definition.location()).and_then(|it| it.source_name);
        let empty = || ExtensionData { source_name: source_name.clone(), ..ExtensionData::default() };
        let output = |directives, supers: &[Name], fields: &[Node<FieldDefinition>]| {
            let fields = fields.iter().filter(|field| field.name != CORTENQL_IGNORE_SYMBOL);
            Ok(ExtensionData {
                applied_directives: self.applied(directives)?,
                supers: supers.iter().map(ToString::to_string).collect(),
                fields: fields.map(|field| self.output_field(field)).collect::<Result<_, _>>()?,
                ..empty()
            })
        };
        let input = |directives, fields: &[Node<InputValueDefinition>]| {
            Ok(ExtensionData {
                applied_directives: self.applied(directives)?,
                fields: fields.iter().map(|field| self.input_field(field)).collect::<Result<_, _>>()?,
                ..empty()
            })
        };
        let enumeration = |directives, values: &[Node<ast::EnumValueDefinition>]| {
            Ok(ExtensionData {
                applied_directives: self.applied(directives)?,
                enum_values: values.iter().map(|value| self.enum_value(value)).collect::<Result<_, _>>()?,
                ..empty()
            })
        };
        let union = |directives, members: &[Name]| {
            let members = members.iter().filter(|name| *name != CORTENQL_IGNORE_SYMBOL);
            Ok(ExtensionData {
                applied_directives: self.applied(directives)?,
                union_members: members.map(ToString::to_string).collect(),
                ..empty()
            })
        };
        match definition {
            Definition::ScalarTypeDefinition(it) => input(&it.directives, &[]),
            Definition::ScalarTypeExtension(it) => input(&it.directives, &[]),
            Definition::ObjectTypeDefinition(it) => output(&it.directives, &it.implements_interfaces, &it.fields),
            Definition::ObjectTypeExtension(it) => output(&it.directives, &it.implements_interfaces, &it.fields),
            Definition::InterfaceTypeDefinition(it) => output(&it.directives, &it.implements_interfaces, &it.fields),
            Definition::InterfaceTypeExtension(it) => output(&it.directives, &it.implements_interfaces, &it.fields),
            Definition::InputObjectTypeDefinition(it) => input(&it.directives, &it.fields),
            Definition::InputObjectTypeExtension(it) => input(&it.directives, &it.fields),
            Definition::EnumTypeDefinition(it) => enumeration(&it.directives, &it.values),
            Definition::EnumTypeExtension(it) => enumeration(&it.directives, &it.values),
            Definition::UnionTypeDefinition(it) => union(&it.directives, &it.members),
            Definition::UnionTypeExtension(it) => union(&it.directives, &it.members),
            _ => Err(illegal_state("Not the definition or extension of a type".into())),
        }
    }

    fn output_field(&self, field: &FieldDefinition) -> Result<FieldData, Throwable> {
        Ok(FieldData {
            name: field.name.to_string(),
            ty: type_expr(&field.ty),
            description: field.description.as_ref().map(ToString::to_string),
            applied_directives: self.applied(&field.directives)?,
            default_value: None,
            args: field.arguments.iter().map(|arg| self.arg(arg)).collect::<Result<_, _>>()?,
        })
    }
    fn input_field(&self, field: &InputValueDefinition) -> Result<FieldData, Throwable> {
        let ArgData { name, ty, description, applied_directives, default_value } = self.arg(field)?;
        Ok(FieldData { name, ty, description, applied_directives, default_value, args: vec![] })
    }
    fn arg(&self, arg: &InputValueDefinition) -> Result<ArgData, Throwable> {
        Ok(ArgData {
            name: arg.name.to_string(),
            ty: type_expr(&arg.ty),
            description: arg.description.as_ref().map(ToString::to_string),
            applied_directives: self.applied(&arg.directives)?,
            default_value: arg.default_value.as_ref().map(|value| Literal::try_from(&**value)).transpose()?,
        })
    }
    fn enum_value(&self, value: &ast::EnumValueDefinition) -> Result<EnumValueData, Throwable> {
        Ok(EnumValueData {
            name: value.value.to_string(),
            description: value.description.as_ref().map(ToString::to_string),
            applied_directives: self.applied(&value.directives)?,
        })
    }
    fn directive(&self, directive: &Node<ast::DirectiveDefinition>) -> Result<DirectiveData, Throwable> {
        let mut allowed_locations = vec![];
        for location in &directive.locations {
            if !allowed_locations.contains(location) {
                allowed_locations.push(*location);
            }
        }
        Ok(DirectiveData {
            name: directive.name.to_string(),
            description: directive.description.as_ref().map(ToString::to_string),
            is_repeatable: directive.repeatable,
            allowed_locations,
            source_name: self.registry.source_location(directive.location()).and_then(|it| it.source_name),
            args: directive.arguments.iter().map(|arg| self.arg(arg)).collect::<Result<_, _>>()?,
        })
    }

    /// Arguments that are not given have their default value.
    fn applied(&self, directives: &DirectiveList) -> Result<Vec<AppliedDirective>, Throwable> {
        let convert = |applied: &Node<ast::Directive>| {
            let name = &applied.name;
            let definition = self.registry.directive_definition(name);
            let definition = definition.or_else(|| STANDARD_DIRECTIVES.directive_definition(name));
            let definition =
                definition.ok_or_else(|| illegal_state(format!("Directive @{name} not found in schema.")))?;
            let argument = |arg: &Node<InputValueDefinition>| {
                let given = applied.arguments.iter().find(|it| it.name == arg.name).map(|it| &it.value);
                let value = match given.or(arg.default_value.as_ref()) {
                    Some(value) => Literal::try_from(&**value)?,
                    None if arg.ty.is_non_null() => {
                        let message = format!("No default value for non-nullable argument {}", arg.name);
                        return Err(illegal_state(message));
                    }
                    None => Literal::Null,
                };
                Ok((arg.name.to_string(), value))
            };
            let arguments = definition.arguments.iter().map(argument).collect::<Result<_, Throwable>>()?;
            Ok(AppliedDirective { name: name.to_string(), arguments })
        };
        directives.iter().map(convert).collect()
    }
}

type Header<'a> = (TypeDefKind, &'a Name, &'a Option<Node<str>>);
fn header_of(definition: &Definition) -> Option<Header<'_>> {
    Some(match definition {
        Definition::ScalarTypeDefinition(it) => (TypeDefKind::Scalar, &it.name, &it.description),
        Definition::ObjectTypeDefinition(it) => (TypeDefKind::Object, &it.name, &it.description),
        Definition::InterfaceTypeDefinition(it) => (TypeDefKind::Interface, &it.name, &it.description),
        Definition::UnionTypeDefinition(it) => (TypeDefKind::Union, &it.name, &it.description),
        Definition::EnumTypeDefinition(it) => (TypeDefKind::Enum, &it.name, &it.description),
        Definition::InputObjectTypeDefinition(it) => (TypeDefKind::Input, &it.name, &it.description),
        _ => return None,
    })
}

fn type_expr(mut ty: &Type) -> TypeExpr {
    let mut list_nullable = vec![];
    loop {
        match ty {
            Type::Named(name) | Type::NonNullNamed(name) => {
                let base_type_nullable = matches!(ty, Type::Named(_));
                return TypeExpr { base_type: name.to_string(), base_type_nullable, list_nullable };
            }
            Type::List(item) | Type::NonNullList(item) => {
                list_nullable.push(matches!(ty, Type::List(_)));
                ty = item;
            }
        }
    }
}

fn illegal_state(message: String) -> Throwable {
    IllegalStateException::new(message).into()
}
