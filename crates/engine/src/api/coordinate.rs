//! The coordinate of a field: its type name and its field name.
use std::fmt;

/// Identifies a field in a schema. As text, it is `Type.field`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Coordinate {
    /// The type that has the field.
    pub type_name: String,
    /// The name of the field.
    pub field_name: String,
}
impl Coordinate {
    /// The field of this type with this name.
    pub fn new(type_name: impl Into<String>, field_name: impl Into<String>) -> Self {
        Self { type_name: type_name.into(), field_name: field_name.into() }
    }
}
impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.type_name, self.field_name)
    }
}

/// Like a [`Coordinate`], but borrows its texts from where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoordinateRef<'a> {
    /// The type that has the field.
    pub type_name: &'a str,
    /// The name of the field.
    pub field_name: &'a str,
}
impl fmt::Display for CoordinateRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.type_name, self.field_name)
    }
}
