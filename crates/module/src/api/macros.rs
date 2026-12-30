//! What generated types have in common. The code generator writes the parts that depend on the
//! fields of a type, and calls these macros for the rest.
//!
//! They are used next to the types of a schema, and one of those can be called `Ok` or `From`. So names of the standard
//! library have their full path here.

/// An enum type, such as `pub enum Episode = "Episode" { NewHope = "NEWHOPE" }`.
#[macro_export]
macro_rules! graphql_enum {
    ($(#[$meta:meta])* pub enum $name:ident = $type_name:literal {
        $($(#[$value_meta:meta])* $value:ident = $value_name:literal),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $($(#[$value_meta])* $value),*
        }
        impl $crate::api::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::api::enums::Enum for $name {
            const VALUES: &'static [(&'static str, Self)] = &[$(($value_name, Self::$value)),*];

            fn name(self) -> &'static str {
                match self {
                    $(Self::$value => $value_name),*
                }
            }
        }
        impl $crate::api::input_value::InputValue for $name {
            fn is_null(value: &$crate::api::reexports::JsonValue) -> bool {
                $crate::api::enums::is_null::<Self>(value)
            }
            fn from_json(
                _: &$crate::api::context::Context,
                _: &$crate::api::reexports::Type,
                value: &$crate::api::reexports::JsonValue,
            ) -> $crate::api::Result<Self> {
                $crate::api::enums::from_json(value)
            }
            fn to_json(self, _: &$crate::api::context::Context) -> $crate::api::Result<$crate::api::reexports::JsonValue> {
                ::core::result::Result::Ok($crate::api::enums::Enum::name(self).into())
            }
        }
        impl $crate::api::output_value::OutputValue for $name {
            type NonNull = Self;

            fn is_null(value: &$crate::api::reexports::EngineValue) -> bool {
                $crate::api::enums::is_engine_null::<Self>(value)
            }
            fn from_engine(
                _: &$crate::api::context::Context,
                _: &$crate::api::reexports::Type,
                value: &$crate::api::reexports::EngineValue,
            ) -> $crate::api::Result<Self> {
                $crate::api::enums::from_engine(value)
            }
            fn to_engine(self, _: &$crate::api::context::Context) -> $crate::api::Result<$crate::api::reexports::EngineValue> {
                ::core::result::Result::Ok($crate::api::reexports::JsonValue::from($crate::api::enums::Enum::name(self)).into())
            }
        }
    };
}

/// An object type and its builder, such as `pub struct Film = "Film", FilmBuilder;`.
#[macro_export]
macro_rules! graphql_object {
    ($(#[$meta:meta])* pub struct $name:ident = $type_name:literal, $builder:ident;) => {
        $(#[$meta])*
        #[derive(Clone)]
        pub struct $name($crate::api::object::ObjectBase);
        impl $crate::api::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::api::reflect::CompositeOutput for $name {}
        impl $crate::api::object::Object for $name {
            fn from_base(base: $crate::api::object::ObjectBase) -> Self {
                Self(base)
            }
            fn base(&self) -> &$crate::api::object::ObjectBase {
                &self.0
            }
        }
        impl $crate::api::output_value::OutputValue for $name {
            type NonNull = Self;

            fn from_engine(
                context: &$crate::api::context::Context,
                _: &$crate::api::reexports::Type,
                value: &$crate::api::reexports::EngineValue,
            ) -> $crate::api::Result<Self> {
                $crate::api::object::to_object(context, $crate::api::object::EngineObjectRef::from_value(value)?)
            }
            fn to_engine(self, _: &$crate::api::context::Context) -> $crate::api::Result<$crate::api::reexports::EngineValue> {
                ::core::result::Result::Ok(self.0.object.into())
            }
        }
        impl $name {
            /// Starts a new object. Fields that are not set stay unset: reading them fails.
            pub fn builder(context: &$crate::api::context::Context) -> $builder {
                $builder($crate::api::object_builder::ObjectBuilder::new(context))
            }
            /// Builds a copy with some fields changed.
            pub fn to_builder(&self) -> $builder {
                $builder($crate::api::object_builder::ObjectBuilder::from_object(self))
            }
        }

        #[doc = concat!("Builds a [`", stringify!($name), "`], with a setter for each field.")]
        pub struct $builder($crate::api::object_builder::ObjectBuilder<$name>);
        impl $builder {
            /// Sets a field by its name in the schema.
            pub fn put(mut self, field_name: &str, value: impl $crate::api::output_value::OutputValue) -> Self {
                self.0.put(field_name, value);
                self
            }
            /// Gives the first error, if any field was set to a wrong value.
            pub fn build(self) -> $crate::api::Result<$name> {
                self.0.build()
            }
        }
    };
}

/// An interface or union type, such as `pub enum SearchResult = "SearchResult" { Film, Person }`
/// with all object types that it can be.
#[macro_export]
macro_rules! graphql_abstract {
    ($(#[$meta:meta])* pub enum $name:ident = $type_name:literal { $($object:ident),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone)]
        pub enum $name {
            $(
                #[doc = concat!("The value is a [`", stringify!($object), "`].")]
                $object($object)
            ),*
        }
        $(impl ::core::convert::From<$object> for $name {
            fn from(object: $object) -> Self {
                Self::$object(object)
            }
        })*
        impl $crate::api::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::api::reflect::CompositeOutput for $name {}
        impl $name {
            /// The data of the object, whichever type it has.
            pub fn base(&self) -> &$crate::api::object::ObjectBase {
                match *self {
                    $(Self::$object(ref object) => $crate::api::object::Object::base(object)),*
                }
            }
        }
        impl $crate::api::output_value::OutputValue for $name {
            type NonNull = Self;

            fn from_engine(
                context: &$crate::api::context::Context,
                _: &$crate::api::reexports::Type,
                value: &$crate::api::reexports::EngineValue,
            ) -> $crate::api::Result<Self> {
                let object = $crate::api::object::EngineObjectRef::from_value(value)?;
                match object.object_type().name.as_str() {
                    $(<$object as $crate::api::reflect::GraphQLType>::NAME => {
                        $crate::api::object::to_object(context, object).map(Self::$object)
                    })*
                    actual => ::core::result::Result::Err($crate::api::object::not_a_subtype($type_name, actual)),
                }
            }
            #[allow(unreachable_code)]
            fn to_engine(self, context: &$crate::api::context::Context) -> $crate::api::Result<$crate::api::reexports::EngineValue> {
                match self {
                    $(Self::$object(object) => $crate::api::output_value::OutputValue::to_engine(object, context)),*
                }
            }
        }
    };
}

/// An input object type and its builder, such as `pub struct Filter = "Filter", FilterBuilder;`. For
/// the arguments of a field, `arguments of "Query", "films"` follows.
#[macro_export]
macro_rules! graphql_input {
    ($(#[$meta:meta])* pub struct $name:ident = $type_name:literal, $builder:ident;) => {
        $crate::graphql_input!(@common $(#[$meta])* $name, $type_name, $builder, |schema| {
            $crate::api::reexports::input_object_type($type_name, schema)
        });
        impl $crate::api::input_value::InputValue for $name {
            fn from_json(
                context: &$crate::api::context::Context,
                _: &$crate::api::reexports::Type,
                value: &$crate::api::reexports::JsonValue,
            ) -> $crate::api::Result<Self> {
                $crate::api::input::from_json(context, value)
            }
            fn to_json(self, _: &$crate::api::context::Context) -> $crate::api::Result<$crate::api::reexports::JsonValue> {
                ::core::result::Result::Ok($crate::api::reexports::JsonMap::clone(&self.0.data).into())
            }
        }
    };
    ($(#[$meta:meta])* pub struct $name:ident = $type_name:literal, $builder:ident,
        arguments of $parent:literal, $field:literal;) => {
        $crate::graphql_input!(@common $(#[$meta])* $name, $type_name, $builder, |schema| {
            $crate::api::reexports::arguments_input_type($type_name, $parent, $field, schema)
        });
        impl $crate::api::input::Arguments for $name {
            fn from_data(
                context: &$crate::api::context::Context,
                data: ::std::sync::Arc<$crate::api::reexports::JsonMap>,
            ) -> $crate::api::Result<Self> {
                $crate::api::input::from_data(context, data)
            }
            fn to_data(&self) -> $crate::api::reexports::JsonMap {
                $crate::api::reexports::JsonMap::clone(&self.0.data)
            }
        }
    };
    (@common $(#[$meta:meta])* $name:ident, $type_name:literal, $builder:ident,
        |$schema:ident| $input_type:block) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Debug)]
        pub struct $name($crate::api::input::InputBase);
        impl $crate::api::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::api::input::InputObject for $name {
            fn input_type(
                $schema: &$crate::api::reexports::EngineSchema,
            ) -> $crate::api::Result<$crate::api::reexports::InputObjectType> {
                $input_type
            }
            fn from_base(base: $crate::api::input::InputBase) -> Self {
                Self(base)
            }
            fn base(&self) -> &$crate::api::input::InputBase {
                &self.0
            }
        }
        impl $name {
            /// Starts a new value. Fields that are not set get their default, if they have one.
            pub fn builder(context: &$crate::api::context::Context) -> $builder {
                $builder($crate::api::input::InputBuilder::new(context))
            }
            /// Builds a copy with some fields changed.
            pub fn to_builder(&self) -> $builder {
                $builder($crate::api::input::InputBuilder::from_input(self))
            }
        }

        #[doc = concat!("Builds a [`", stringify!($name), "`], with a setter for each field.")]
        pub struct $builder($crate::api::input::InputBuilder<$name>);
        impl $builder {
            /// Gives the first error, if a field is missing or was set to a wrong value.
            pub fn build(self) -> $crate::api::Result<$name> {
                self.0.build()
            }
        }
    };
}

/// Markers for the fields of a type, each such as `pub Title: Film, "title" => Option<String>;`. A
/// field with selections has its type at the end: `=> Vec<Film>, composite Film`. Fields of inputs
/// have no type.
#[macro_export]
macro_rules! graphql_fields {
    ($($(#[$meta:meta])* pub $name:ident: $parent:ty, $field_name:literal
        $(=> $value:ty $(, composite $composite:ty)?)?;)*) => {$(
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name;
        impl $crate::api::reflect::Field for $name {
            type Parent = $parent;
            const NAME: &'static str = $field_name;
        }
        $(
            impl $crate::api::reflect::OutputField for $name {
                type Value = $value;
            }
            $(impl $crate::api::reflect::CompositeField for $name {
                type Type = $composite;
            })?
        )?
    )*};
}
