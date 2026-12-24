//! How the attributes read the types that somebody wrote.
use syn::{Attribute, Error, GenericParam, Generics, Result, Type};

/// The type without parentheses, and without the invisible group that a type has if it is a `$name:ty` of a
/// `macro_rules!`.
pub(crate) fn plain(ty: &Type) -> &Type {
    match ty {
        Type::Group(group) => plain(&group.elem),
        Type::Paren(paren) => plain(&paren.elem),
        ty => ty,
    }
}

/// Fails with `message` if there is a type or a constant among the generics. Lifetimes change nothing for a call.
pub(crate) fn only_lifetimes(generics: &Generics, message: &str) -> Result<()> {
    match generics.params.iter().all(|parameter| matches!(parameter, GenericParam::Lifetime(_))) {
        true => Ok(()),
        false => Err(Error::new_spanned(generics, message)),
    }
}

/// Fails if a parameter with these attributes is only there in some builds. The attribute that is expanded cannot know
/// in which.
pub(crate) fn always_there(attributes: &[Attribute]) -> Result<()> {
    match attributes.iter().find(|attribute| attribute.path().is_ident("cfg")) {
        Some(cfg) => Err(Error::new_spanned(cfg, "#[cfg] does not work on a parameter: put it on the function")),
        None => Ok(()),
    }
}
