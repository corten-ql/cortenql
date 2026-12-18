//! Answers queries about the schema, and `__typename`. Upstream, graphql-java does most of this.
use std::sync::Arc;

use apollo_compiler::ast::{DirectiveDefinition, EnumValueDefinition, FieldDefinition, InputValueDefinition, Type};
use apollo_compiler::schema::{Component, ExtendedType};
use apollo_compiler::{Name, Node, Schema};
use serde_json::Value as JsonValue;
use viaduct_graphql::source_location::SourceLocation;

use crate::api::engine_value::EngineValue;
use crate::api::graph_ql_error::{ErrorClassification, GraphQLError};
use crate::api::viaduct_data_fetching_environment::ViaductDataFetchingEnvironment;
use crate::deferred::deferred::Outcome;
use crate::runtime::execution::field_helpers::{collect_fields, illegal_state};
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::resolvers::data_fetcher::{field_location, DataFetcher, DataFetchingEnvironment};
use crate::runtime::value::Value;

/// The error if the operation asks about the schema although it may not.
pub fn check_introspection(
    parameters: &ExecutionParameters,
    is_introspection_disabled: bool,
) -> Outcome<Option<GraphQLError>> {
    let schema = parameters.schema().schema();
    let query_type = schema.schema_definition.query.as_ref().and_then(|query| schema.get_object(query));
    let (true, Some(query_type)) = (is_introspection_disabled, query_type) else { return Ok(None) };
    let collected = collect_fields(query_type, parameters)?;
    let mut fields = collected.fields.values();
    let disallowed = fields.find(|field| field.field_name() == "__schema" || field.field_name() == "__type");
    Ok(disallowed.map(|field| introspection_disabled_error(field_location(parameters, field))))
}

fn introspection_disabled_error(location: Option<SourceLocation>) -> GraphQLError {
    GraphQLError {
        locations: Some(location.into_iter().collect()),
        error_type: ErrorClassification::of("IntrospectionDisabled"),
        ..GraphQLError::new("Introspection has been disabled for this request")
    }
}

/// A part of the schema, as the source of the introspection types.
enum Item {
    Schema,
    /// `__Type`.
    Type(Type),
    Field(Component<FieldDefinition>),
    InputValue(Node<InputValueDefinition>),
    EnumValue(Component<EnumValueDefinition>),
    Directive(Node<DirectiveDefinition>),
}

pub struct IntrospectionDataFetcher;
impl DataFetcher for IntrospectionDataFetcher {
    fn get(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Value<EngineValue>> {
        let schema = environment.parameters.schema().schema();
        let name = environment.field.field_name().as_str();
        Ok(Value::Sync(match name {
            "__typename" => text(&environment.parent_type().name),
            "__schema" => item(Item::Schema),
            "__type" => {
                let type_name = environment.arguments().get("name").and_then(JsonValue::as_str).unwrap_or_default();
                schema.types.get(type_name).map_or(EngineValue::Null, |ty| named(ty.name()))
            }
            _ => {
                let source = match &environment.parameters.source {
                    EngineValue::Opaque(source) => source.downcast_ref::<Item>(),
                    _ => None,
                };
                let source = source.ok_or_else(|| illegal_state("Expected a part of the schema"))?;
                let include_deprecated = environment.arguments().get("includeDeprecated");
                source.read(name, schema, include_deprecated == Some(&JsonValue::Bool(true)))
            }
        }))
    }
}

impl Item {
    fn read(&self, field_name: &str, schema: &Schema, include_deprecated: bool) -> EngineValue {
        match self {
            Self::Schema => read_schema(field_name, schema),
            Self::Type(ty) => read_type(ty, field_name, schema, include_deprecated),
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

fn read_type(ty: &Type, field_name: &str, schema: &Schema, include_deprecated: bool) -> EngineValue {
    let name = match ty {
        Type::Named(name) => name,
        Type::List(item_type) => {
            return match field_name {
                "kind" => text("LIST"),
                "ofType" => item(Item::Type((**item_type).clone())),
                _ => EngineValue::Null,
            }
        }
        non_null => {
            return match field_name {
                "kind" => text("NON_NULL"),
                "ofType" => item(Item::Type(non_null.clone().nullable())),
                _ => EngineValue::Null,
            }
        }
    };
    let Some(definition) = schema.types.get(name) else { return EngineValue::Null };
    let is_visible = |directives: &apollo_compiler::ast::DirectiveList| {
        include_deprecated || !directives.has("deprecated")
    };
    match (field_name, definition) {
        ("kind", _) => text(match definition {
            ExtendedType::Scalar(_) => "SCALAR",
            ExtendedType::Object(_) => "OBJECT",
            ExtendedType::Interface(_) => "INTERFACE",
            ExtendedType::Union(_) => "UNION",
            ExtendedType::Enum(_) => "ENUM",
            ExtendedType::InputObject(_) => "INPUT_OBJECT",
        }),
        ("name", _) => text(name),
        ("description", _) => definition.description().map_or(EngineValue::Null, |description| text(description)),
        ("specifiedByURL", ExtendedType::Scalar(scalar)) => {
            let directive = scalar.directives.get("specifiedBy");
            let url = directive.and_then(|directive| directive.specified_argument_by_name("url"));
            url.and_then(|url| url.as_str()).map_or(EngineValue::Null, text)
        }
        ("fields", ExtendedType::Object(_) | ExtendedType::Interface(_)) => {
            let fields = match definition {
                ExtendedType::Object(object) => &object.fields,
                ExtendedType::Interface(interface) => &interface.fields,
                _ => return EngineValue::Null,
            };
            let fields = fields.values().filter(|field| is_visible(&field.directives));
            list(fields.map(|field| item(Item::Field(field.clone()))))
        }
        ("interfaces", ExtendedType::Object(object)) => list(object.implements_interfaces.iter().map(|i| named(i))),
        ("interfaces", ExtendedType::Interface(interface)) => {
            list(interface.implements_interfaces.iter().map(|i| named(i)))
        }
        ("possibleTypes", ExtendedType::Interface(_)) => {
            sorted_types(schema, |ty| ty.is_object() && schema.is_subtype(name, ty.name()))
        }
        ("possibleTypes", ExtendedType::Union(union)) => list(union.members.iter().map(|member| named(member))),
        ("enumValues", ExtendedType::Enum(definition)) => {
            let values = definition.values.values().filter(|value| is_visible(&value.directives));
            list(values.map(|value| item(Item::EnumValue(value.clone()))))
        }
        ("inputFields", ExtendedType::InputObject(input)) => {
            let fields = input.fields.values().filter(|field| is_visible(&field.directives));
            list(fields.map(|field| item(Item::InputValue(field.node.clone()))))
        }
        _ => EngineValue::Null,
    }
}

fn sorted_types(schema: &Schema, filter: impl Fn(&ExtendedType) -> bool) -> EngineValue {
    let mut names: Vec<&Name> = schema.types.values().filter(|ty| filter(ty)).map(ExtendedType::name).collect();
    names.sort();
    list(names.into_iter().map(named))
}

fn input_values(values: &[Node<InputValueDefinition>], include_deprecated: bool) -> EngineValue {
    let values = values.iter().filter(|value| include_deprecated || !value.directives.has("deprecated"));
    list(values.map(|value| item(Item::InputValue(value.clone()))))
}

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

fn text(text: &str) -> EngineValue {
    EngineValue::Scalar(text.into())
}
fn description(description: &Option<Node<str>>) -> EngineValue {
    description.as_ref().map_or(EngineValue::Null, |description| text(description))
}
fn item(item: Item) -> EngineValue {
    EngineValue::Opaque(Arc::new(item))
}
fn named(name: &Name) -> EngineValue {
    item(Item::Type(Type::Named(name.clone())))
}
fn list(items: impl Iterator<Item = EngineValue>) -> EngineValue {
    items.collect::<Vec<_>>().into()
}
