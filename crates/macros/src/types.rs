//! How the attributes read the types that somebody wrote.
use syn::Type;

/// The type without parentheses, and without the invisible group that a type has if it is a `$name:ty` of a
/// `macro_rules!`.
pub(crate) fn plain(ty: &Type) -> &Type {
    match ty {
        Type::Group(group) => plain(&group.elem),
        Type::Paren(paren) => plain(&paren.elem),
        ty => ty,
    }
}
