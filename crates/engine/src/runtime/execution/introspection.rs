//! Answers queries about the schema, and `__typename`. Upstream, graphql-java does most of this.
//!
//! `fetch` gives the values of `__typename`, `__schema`, `__type` and of all fields of
//! the introspection types. `__schema` and `__type` give an opaque `Item`, a part of the schema, and the
//! fields below read from the `Item` that is their source. `wiring::query_limits` refuses such queries if the
//! service does not allow them.
use std::sync::Arc;

use apollo_compiler::ast::{
    DirectiveDefinition, DirectiveList, EnumValueDefinition, FieldDefinition, InputValueDefinition, Type,
    Value as Literal,
};
use apollo_compiler::schema::{Component, ExtendedType};
use apollo_compiler::{Name, Node, Schema};
use serde_json::Value as JsonValue;

use crate::api::engine_value::EngineValue;
use crate::runtime::execution::field_helpers::internal_error;
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;
use crate::runtime::value::Outcome;

/// A part of the schema, as the source of the fields of the introspection types.
enum Item {
    /// `__Schema`.
    Schema,
    /// `__Type`: a named type, or a list or non-null type around one.
    Type(Type),
    /// `__Field`.
    Field(Component<FieldDefinition>),
    /// `__InputValue`: an argument or a field of an input object.
    InputValue(Node<InputValueDefinition>),
    /// `__EnumValue`.
    EnumValue(Component<EnumValueDefinition>),
    /// `__Directive`.
    Directive(Node<DirectiveDefinition>),
}

/// Fetches `__typename`, `__schema`, `__type`, and the fields of the introspection types.
///
/// The answers are always about the schema of the client. `__type` is null for a name that it does not have. The fields of introspection types fail if their source is not
/// a part of the schema that this function gave.
pub fn fetch(environment: &DataFetchingEnvironment) -> Outcome<EngineValue> {
    // Not the active schema: below the root, an operation that also asks for data can ask about the schema.
    let schema = environment.parameters.request.scoped_schema.schema();
    let name = environment.field.field_name().as_str();
    Ok(match name {
        "__typename" => text(&environment.parameters.current_object_engine_result.object_type().name),
        "__schema" => item(Item::Schema),
        "__type" => {
            let type_name = environment.arguments.get("name").and_then(JsonValue::as_str).unwrap_or_default();
            schema.types.get(type_name).map_or(EngineValue::Null, |type_definition| named(type_definition.name()))
        }
        _ => {
            let source = match &environment.parameters.source {
                EngineValue::Opaque(source) => source.downcast_ref::<Item>(),
                _ => None,
            };
            let source = source.ok_or_else(|| internal_error("Expected a part of the schema"))?;
            let include_deprecated = environment.arguments.get("includeDeprecated");
            source.read(name, schema, include_deprecated == Some(&JsonValue::Bool(true)))
        }
    })
}

impl Item {
    /// The value of an introspection field of this part. Null for a field that the part does not have.
    /// `include_deprecated` is the argument of `fields`, `args`, `enumValues` and `inputFields`.
    fn read(&self, field_name: &str, schema: &Schema, include_deprecated: bool) -> EngineValue {
        match self {
            Self::Schema => read_schema(field_name, schema),
            Self::Type(graphql_type) => read_type(graphql_type, field_name, schema, include_deprecated),
            Self::Field(field) => match field_name {
                "name" => text(&field.name),
                "description" => description(&field.description),
                "args" => input_values(&field.arguments, include_deprecated),
                "type" => item(Self::Type(field.ty.clone())),
                _ => deprecation(field_name, field.directives.get("deprecated"), schema),
            },
            Self::InputValue(input) => match field_name {
                "name" => text(&input.name),
                "description" => description(&input.description),
                "type" => item(Self::Type((*input.ty).clone())),
                "defaultValue" => {
                    let default = input.default_value.as_ref();
                    let default = default.and_then(|default| visible_default(schema, &input.ty, default));
                    default.map_or(EngineValue::Null, |value| text(&value.serialize().no_indent().to_string()))
                }
                _ => deprecation(field_name, input.directives.get("deprecated"), schema),
            },
            Self::EnumValue(value) => match field_name {
                "name" => text(&value.value),
                "description" => description(&value.description),
                _ => deprecation(field_name, value.directives.get("deprecated"), schema),
            },
            Self::Directive(directive) => match field_name {
                "name" => text(&directive.name),
                "description" => description(&directive.description),
                "locations" => list(directive.locations.iter().map(|location| text(location.name()))),
                "args" => input_values(&directive.arguments, include_deprecated),
                "isRepeatable" => EngineValue::Scalar(directive.repeatable.into()),
                _ => EngineValue::Null,
            },
        }
    }
}

/// A field of `__Schema`. The types are sorted by name.
fn read_schema(field_name: &str, schema: &Schema) -> EngineValue {
    let definition = &schema.schema_definition;
    let root = |root: &Option<apollo_compiler::schema::ComponentName>| {
        root.as_ref().map_or(EngineValue::Null, |root| named(&root.name))
    };
    match field_name {
        "description" => description(&definition.description),
        "types" => sorted_types(schema, |_| true),
        "queryType" => root(&definition.query),
        "mutationType" => root(&definition.mutation),
        "subscriptionType" => root(&definition.subscription),
        "directives" => {
            list(schema.directive_definitions.values().map(|directive| item(Item::Directive(directive.clone()))))
        }
        _ => EngineValue::Null,
    }
}

/// A field of `__Type`. A field that the kind of type does not have is null, and so is every field of a type that
/// the schema does not know.
fn read_type(graphql_type: &Type, field_name: &str, schema: &Schema, include_deprecated: bool) -> EngineValue {
    match graphql_type {
        Type::Named(name) => match schema.types.get(name) {
            Some(definition) => read_named_type(definition, field_name, schema, include_deprecated),
            None => EngineValue::Null,
        },
        Type::List(item_type) => read_wrapping_type("LIST", item_type, field_name),
        non_null => read_wrapping_type("NON_NULL", &non_null.clone().nullable(), field_name),
    }
}

/// A field of a list or non-null type. These only have `kind` and `ofType`, the type that they are around.
fn read_wrapping_type(kind: &str, inner: &Type, field_name: &str) -> EngineValue {
    match field_name {
        "kind" => text(kind),
        "ofType" => item(Item::Type(inner.clone())),
        _ => EngineValue::Null,
    }
}

/// A field of a type that has a name.
fn read_named_type(
    definition: &ExtendedType,
    field_name: &str,
    schema: &Schema,
    include_deprecated: bool,
) -> EngineValue {
    match field_name {
        "kind" => text(kind_of(definition)),
        "name" => text(definition.name()),
        "description" => definition.description().map_or(EngineValue::Null, |description| text(description)),
        "specifiedByURL" => specified_by_url(definition),
        "fields" => fields_of(definition, include_deprecated),
        "interfaces" => interfaces_of(definition),
        "possibleTypes" => possible_types_of(definition, schema),
        "enumValues" => enum_values_of(definition, include_deprecated),
        "inputFields" => input_fields_of(definition, include_deprecated),
        "isOneOf" => match definition {
            ExtendedType::InputObject(input) => EngineValue::Scalar(input.directives.has("oneOf").into()),
            _ => EngineValue::Null,
        },
        _ => EngineValue::Null,
    }
}

/// The value of the enum `__TypeKind` for a type that has a name.
fn kind_of(definition: &ExtendedType) -> &'static str {
    match definition {
        ExtendedType::Scalar(_) => "SCALAR",
        ExtendedType::Object(_) => "OBJECT",
        ExtendedType::Interface(_) => "INTERFACE",
        ExtendedType::Union(_) => "UNION",
        ExtendedType::Enum(_) => "ENUM",
        ExtendedType::InputObject(_) => "INPUT_OBJECT",
    }
}

/// The argument of `@specifiedBy` on a scalar.
fn specified_by_url(definition: &ExtendedType) -> EngineValue {
    let ExtendedType::Scalar(scalar) = definition else { return EngineValue::Null };
    let Some(directive) = scalar.directives.get("specifiedBy") else { return EngineValue::Null };
    let url = directive.specified_argument_by_name("url");
    url.and_then(|url| url.as_str()).map_or(EngineValue::Null, text)
}

/// The fields of an object or an interface.
fn fields_of(definition: &ExtendedType, include_deprecated: bool) -> EngineValue {
    let fields = match definition {
        ExtendedType::Object(object) => &object.fields,
        ExtendedType::Interface(interface) => &interface.fields,
        _ => return EngineValue::Null,
    };
    let fields = fields.values().filter(|field| is_listed(&field.directives, include_deprecated));
    list(fields.map(|field| item(Item::Field(field.clone()))))
}

/// The interfaces that an object or an interface implements.
fn interfaces_of(definition: &ExtendedType) -> EngineValue {
    let interfaces = match definition {
        ExtendedType::Object(object) => &object.implements_interfaces,
        ExtendedType::Interface(interface) => &interface.implements_interfaces,
        _ => return EngineValue::Null,
    };
    list(interfaces.iter().map(|interface| named(interface)))
}

/// The objects that a value of an interface or a union can be.
fn possible_types_of(definition: &ExtendedType, schema: &Schema) -> EngineValue {
    match definition {
        ExtendedType::Interface(interface) => sorted_types(schema, |type_definition| {
            type_definition.is_object() && schema.is_subtype(&interface.name, type_definition.name())
        }),
        ExtendedType::Union(union) => list(union.members.iter().map(|member| named(member))),
        _ => EngineValue::Null,
    }
}

/// The values of an enum.
fn enum_values_of(definition: &ExtendedType, include_deprecated: bool) -> EngineValue {
    let ExtendedType::Enum(definition) = definition else { return EngineValue::Null };
    let values = definition.values.values().filter(|value| is_listed(&value.directives, include_deprecated));
    list(values.map(|value| item(Item::EnumValue(value.clone()))))
}

/// The fields of an input object.
fn input_fields_of(definition: &ExtendedType, include_deprecated: bool) -> EngineValue {
    let ExtendedType::InputObject(input) = definition else { return EngineValue::Null };
    let fields = input.fields.values().filter(|field| is_listed(&field.directives, include_deprecated));
    list(fields.map(|field| item(Item::InputValue(field.node.clone()))))
}

/// Whether a part of the schema with these directives is listed. Deprecated ones only are if they are asked for.
fn is_listed(directives: &DirectiveList, include_deprecated: bool) -> bool {
    include_deprecated || !directives.has("deprecated")
}

/// The types of the schema that pass the filter, sorted by name.
fn sorted_types(schema: &Schema, filter: impl Fn(&ExtendedType) -> bool) -> EngineValue {
    let mut names: Vec<&Name> =
        schema.types.values().filter(|type_definition| filter(type_definition)).map(ExtendedType::name).collect();
    names.sort();
    list(names.into_iter().map(named))
}

/// The arguments as a list of `__InputValue`, without deprecated ones unless they are asked for.
fn input_values(values: &[Node<InputValueDefinition>], include_deprecated: bool) -> EngineValue {
    let values = values.iter().filter(|value| is_listed(&value.directives, include_deprecated));
    list(values.map(|value| item(Item::InputValue(value.clone()))))
}

/// The default value without the input fields that `schema`, which is that of the client, does not have. A resolver still
/// gets them. `None` if an enum value in it is hidden, because no other value would be true.
fn visible_default(schema: &Schema, input_type: &Type, default: &Node<Literal>) -> Option<Node<Literal>> {
    let visible = match &**default {
        Literal::List(items) => {
            let items = items.iter().map(|item| visible_default(schema, input_type.item_type(), item));
            Literal::List(items.collect::<Option<_>>()?)
        }
        Literal::Object(given) => {
            // Any other type is a scalar such as `JSON`, which has no fields to hide.
            let Some(input) = schema.get_input_object(input_type.inner_named_type()) else {
                return Some(default.clone());
            };
            let given = given.iter().filter_map(|(name, value)| Some((name, value, input.fields.get(name)?)));
            let fields =
                given.map(|(name, value, field)| Some((name.clone(), visible_default(schema, &field.ty, value)?)));
            Literal::Object(fields.collect::<Option<_>>()?)
        }
        Literal::Enum(value) => {
            let is_hidden = schema
                .get_enum(input_type.inner_named_type())
                .is_some_and(|enum_type| !enum_type.values.contains_key(value));
            return (!is_hidden).then(|| default.clone());
        }
        _ => return Some(default.clone()),
    };
    Some(Node::new(visible))
}

/// `isDeprecated` or `deprecationReason`, from the `@deprecated` directive of a definition. Null for other
/// fields.
fn deprecation(
    field_name: &str,
    directive: Option<&Node<apollo_compiler::ast::Directive>>,
    schema: &Schema,
) -> EngineValue {
    match (field_name, directive) {
        ("isDeprecated", directive) => EngineValue::Scalar(directive.is_some().into()),
        ("deprecationReason", Some(directive)) => {
            let reason = directive.argument_by_name("reason", schema).ok();
            reason.and_then(|reason| reason.as_str()).map_or(EngineValue::Null, text)
        }
        _ => EngineValue::Null,
    }
}

/// A string value.
fn text(text: &str) -> EngineValue {
    EngineValue::Scalar(text.into())
}
fn description(description: &Option<Node<str>>) -> EngineValue {
    description.as_ref().map_or(EngineValue::Null, |description| text(description))
}
/// The part as an opaque value, which the fields below it get as their source.
fn item(item: Item) -> EngineValue {
    EngineValue::Opaque(Arc::new(item))
}
/// The `__Type` of a named type.
fn named(name: &Name) -> EngineValue {
    item(Item::Type(Type::Named(name.clone())))
}
fn list(items: impl Iterator<Item = EngineValue>) -> EngineValue {
    items.collect::<Vec<_>>().into()
}
