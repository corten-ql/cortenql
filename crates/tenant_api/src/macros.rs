//! What generated types have in common. The code generator writes the parts that depend on the
//! fields of a type, and calls these macros for the rest.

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
        impl $crate::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::enums::Enum for $name {
            const VALUES: &'static [(&'static str, Self)] = &[$(($value_name, Self::$value)),*];

            fn name(self) -> &'static str {
                match self {
                    $(Self::$value => $value_name),*
                }
            }
        }
        impl $crate::input_value::InputValue for $name {
            fn is_null(value: &$crate::reexports::JsonValue) -> bool {
                $crate::enums::is_null::<Self>(value)
            }
            fn from_json(
                _: &$crate::context::Context,
                _: &$crate::reexports::Type,
                value: &$crate::reexports::JsonValue,
            ) -> $crate::Result<Self> {
                $crate::enums::from_json(value)
            }
            fn to_json(self, _: &$crate::context::Context) -> $crate::Result<$crate::reexports::JsonValue> {
                Ok($crate::enums::Enum::name(self).into())
            }
        }
        impl $crate::output_value::OutputValue for $name {
            type NonNull = Self;

            fn is_null(value: &$crate::reexports::EngineValue) -> bool {
                $crate::enums::is_engine_null::<Self>(value)
            }
            fn from_engine(
                _: &$crate::context::Context,
                _: &$crate::reexports::Type,
                value: &$crate::reexports::EngineValue,
            ) -> $crate::Result<Self> {
                $crate::enums::from_engine(value)
            }
            fn to_engine(self, _: &$crate::context::Context) -> $crate::Result<$crate::reexports::EngineValue> {
                Ok($crate::reexports::JsonValue::from($crate::enums::Enum::name(self)).into())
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
        pub struct $name($crate::object::ObjectBase);
        impl $crate::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::reflect::CompositeOutput for $name {}
        impl $crate::object::Object for $name {
            fn from_base(base: $crate::object::ObjectBase) -> Self {
                Self(base)
            }
            fn base(&self) -> &$crate::object::ObjectBase {
                &self.0
            }
        }
        impl $crate::output_value::OutputValue for $name {
            type NonNull = Self;

            fn from_engine(
                context: &$crate::context::Context,
                _: &$crate::reexports::Type,
                value: &$crate::reexports::EngineValue,
            ) -> $crate::Result<Self> {
                $crate::object::to_object(context, $crate::object::EngineObjectRef::from_value(value)?)
            }
            fn to_engine(self, _: &$crate::context::Context) -> $crate::Result<$crate::reexports::EngineValue> {
                Ok(self.0.into_engine_object().into())
            }
        }
        impl $name {
            /// Starts a new object. Fields that are not set stay unset: reading them fails.
            pub fn builder(context: &$crate::context::Context) -> $builder {
                $builder($crate::object_builder::ObjectBuilder::new(context))
            }
            /// Builds a copy with some fields changed.
            pub fn to_builder(&self) -> $builder {
                $builder($crate::object_builder::ObjectBuilder::from_object(self))
            }
        }

        #[doc = concat!("Builds a [`", stringify!($name), "`], with a setter for each field.")]
        pub struct $builder($crate::object_builder::ObjectBuilder<$name>);
        impl $builder {
            /// Sets a field by its name in the schema.
            pub fn put(mut self, field_name: &str, value: impl $crate::output_value::OutputValue) -> Self {
                self.0.put(field_name, value);
                self
            }
            /// Gives the first error, if any field was set to a wrong value.
            pub fn build(self) -> $crate::Result<$name> {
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
        $(impl From<$object> for $name {
            fn from(object: $object) -> Self {
                Self::$object(object)
            }
        })*
        impl $crate::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::reflect::CompositeOutput for $name {}
        impl $name {
            /// The data of the object, whichever type it has.
            pub fn base(&self) -> &$crate::object::ObjectBase {
                match *self {
                    $(Self::$object(ref object) => $crate::object::Object::base(object)),*
                }
            }
        }
        impl $crate::output_value::OutputValue for $name {
            type NonNull = Self;

            fn from_engine(
                context: &$crate::context::Context,
                _: &$crate::reexports::Type,
                value: &$crate::reexports::EngineValue,
            ) -> $crate::Result<Self> {
                let object = $crate::object::EngineObjectRef::from_value(value)?;
                match object.object_type().name.as_str() {
                    $(<$object as $crate::reflect::GraphQLType>::NAME => {
                        $crate::object::to_object(context, object).map(Self::$object)
                    })*
                    actual => Err($crate::object::not_a_subtype($type_name, actual)),
                }
            }
            #[allow(unreachable_code)]
            fn to_engine(self, context: &$crate::context::Context) -> $crate::Result<$crate::reexports::EngineValue> {
                match self {
                    $(Self::$object(object) => $crate::output_value::OutputValue::to_engine(object, context)),*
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
            $crate::reexports::input_object_type($type_name, schema)
        });
        impl $crate::input_value::InputValue for $name {
            fn from_json(
                context: &$crate::context::Context,
                _: &$crate::reexports::Type,
                value: &$crate::reexports::JsonValue,
            ) -> $crate::Result<Self> {
                $crate::input::from_json(context, value)
            }
            fn to_json(self, _: &$crate::context::Context) -> $crate::Result<$crate::reexports::JsonValue> {
                Ok(self.0.data().clone().into())
            }
        }
    };
    ($(#[$meta:meta])* pub struct $name:ident = $type_name:literal, $builder:ident,
        arguments of $parent:literal, $field:literal;) => {
        $crate::graphql_input!(@common $(#[$meta])* $name, $type_name, $builder, |schema| {
            $crate::reexports::arguments_input_type($type_name, $parent, $field, schema)
        });
        impl $crate::input::Arguments for $name {
            fn from_data(
                context: &$crate::context::Context,
                data: &$crate::reexports::JsonMap,
            ) -> $crate::Result<Self> {
                $crate::input::from_data(context, data)
            }
            fn to_data(&self) -> $crate::reexports::JsonMap {
                self.0.data().clone()
            }
        }
    };
    (@common $(#[$meta:meta])* $name:ident, $type_name:literal, $builder:ident,
        |$schema:ident| $input_type:block) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Debug)]
        pub struct $name($crate::input::InputBase);
        impl $crate::reflect::GraphQLType for $name {
            const NAME: &'static str = $type_name;
        }
        impl $crate::input::InputObject for $name {
            fn input_type(
                $schema: &$crate::reexports::EngineSchema,
            ) -> $crate::Result<$crate::reexports::InputObjectType> {
                $input_type
            }
            fn from_base(base: $crate::input::InputBase) -> Self {
                Self(base)
            }
            fn base(&self) -> &$crate::input::InputBase {
                &self.0
            }
        }
        impl $name {
            /// Starts a new value. Fields that are not set get their default, if they have one.
            pub fn builder(context: &$crate::context::Context) -> $builder {
                $builder($crate::input::InputBuilder::new(context))
            }
            /// Builds a copy with some fields changed.
            pub fn to_builder(&self) -> $builder {
                $builder($crate::input::InputBuilder::from_input(self))
            }
        }

        #[doc = concat!("Builds a [`", stringify!($name), "`], with a setter for each field.")]
        pub struct $builder($crate::input::InputBuilder<$name>);
        impl $builder {
            /// Gives the first error, if a field is missing or was set to a wrong value.
            pub fn build(self) -> $crate::Result<$name> {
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
        impl $crate::reflect::Field for $name {
            type Parent = $parent;
            const NAME: &'static str = $field_name;
        }
        $(
            impl $crate::reflect::OutputField for $name {
                type Value = $value;
            }
            $(impl $crate::reflect::CompositeField for $name {
                type Type = $composite;
            })?
        )?
    )*};
}
