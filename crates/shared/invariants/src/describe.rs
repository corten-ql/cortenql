//! `toString()` as Kotlin string templates render it, for the types the checkers accept.
use std::sync::Arc;

pub trait Describe {
    /// Kotlin: `"$value"`.
    fn describe(&self) -> String;
    /// Kotlin: `value == null`.
    fn is_null(&self) -> bool {
        false
    }
}

macro_rules! describe_with {
    ($format:literal: $($t:ty),*) => {
        $(impl Describe for $t {
            fn describe(&self) -> String {
                format!($format, self)
            }
        })*
    };
}
describe_with!("{}": i8, i16, i32, i64, u8, u16, u32, u64, usize, bool, char, str, String);
// Debug keeps the trailing ".0" that Kotlin prints.
describe_with!("{:?}": f32, f64);

impl<T: Describe + ?Sized> Describe for &T {
    fn describe(&self) -> String {
        (**self).describe()
    }
    fn is_null(&self) -> bool {
        (**self).is_null()
    }
}
impl<T: Describe + ?Sized> Describe for Arc<T> {
    fn describe(&self) -> String {
        (**self).describe()
    }
    fn is_null(&self) -> bool {
        (**self).is_null()
    }
}
impl<T: Describe> Describe for Option<T> {
    fn describe(&self) -> String {
        self.as_ref().map_or_else(|| "null".to_owned(), Describe::describe)
    }
    fn is_null(&self) -> bool {
        self.as_ref().is_none_or(Describe::is_null)
    }
}
impl<T: Describe> Describe for [T] {
    fn describe(&self) -> String {
        format!("[{}]", join(self))
    }
}
impl<T: Describe> Describe for Vec<T> {
    fn describe(&self) -> String {
        self.as_slice().describe()
    }
}

pub(crate) fn join<T: Describe>(items: impl IntoIterator<Item = T>) -> String {
    items.into_iter().map(|i| i.describe()).collect::<Vec<_>>().join(", ")
}

/// The two `isEmpty` overloads upstream has, for iterables and for text.
pub trait Emptiable {
    fn has_no_elements(&self) -> bool;
    fn describe_contents(&self) -> String;
}
impl<T: Describe> Emptiable for [T] {
    fn has_no_elements(&self) -> bool {
        self.is_empty()
    }
    fn describe_contents(&self) -> String {
        self.describe()
    }
}
impl<T: Describe> Emptiable for Vec<T> {
    fn has_no_elements(&self) -> bool {
        self.is_empty()
    }
    fn describe_contents(&self) -> String {
        self.describe()
    }
}
impl Emptiable for str {
    fn has_no_elements(&self) -> bool {
        self.is_empty()
    }
    fn describe_contents(&self) -> String {
        format!("[{self}]")
    }
}
