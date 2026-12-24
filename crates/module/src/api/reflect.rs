//! Types and fields of the schema as Rust types. The generated code implements these traits.
use crate::api::input::Arguments;
use crate::api::object::Object;
use crate::api::output_value::OutputValue;

/// A type of the schema, as a Rust type.
pub trait GraphQLType: 'static {
    /// The name of the type in the schema.
    const NAME: &'static str;
}

/// An object, interface or union type.
pub trait CompositeOutput: GraphQLType {}

/// Stands for the selections on a field whose type cannot have any.
pub enum NotComposite {}
impl GraphQLType for NotComposite {
    const NAME: &'static str = "__NotComposite";
}
impl CompositeOutput for NotComposite {}

/// The `Node` interface, or a type that implements it.
pub trait NodeOutput: CompositeOutput {}

/// An object type that implements `Node`.
pub trait NodeObject: NodeOutput + Object {}

/// The query type.
pub trait Query: Object {}

/// The mutation type.
pub trait Mutation: Object {}

/// A field of an object, interface, input or arguments type.
pub trait Field: 'static {
    /// The type that has the field.
    type Parent: GraphQLType;
    /// The name of the field in the schema.
    const NAME: &'static str;
}

/// A field of an object or interface type.
pub trait OutputField: Field {
    /// An `Option` if the field is nullable.
    type Value: OutputValue;
}

/// A field that has selections of its own.
pub trait CompositeField: OutputField {
    /// The type of the field without lists and non-null.
    type Type: CompositeOutput;
}

/// A field that can be reached from the query type through fields without arguments, and whose type
/// is an object type. See
/// [`root_field_ref`](crate::api::resolver_context::ResolverContext::root_field_ref).
pub trait RootObjectField: CompositeField<Type: Object> {
    /// The arguments of the field, or `NoArguments`.
    type Arguments: Arguments;
    /// The names of the fields from the query type to this one, such as `["viewer", "account"]`.
    const PATH: &'static [&'static str];
}

/// An object type with the `@edge` directive.
pub trait Edge: Object {
    /// The type of the `node` field without the non-null.
    type Node: OutputValue;
}

/// An object type with the `@connection` directive.
pub trait Connection: Object {
    /// The type of the edges of the connection.
    type Edge: Edge;
}
