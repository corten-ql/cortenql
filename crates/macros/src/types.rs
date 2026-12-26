//! How the attributes read the types that somebody wrote.
use proc_macro2::{TokenStream as Tokens, TokenTree};
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::{Attribute, Error, GenericParam, Generics, Meta, Result, Token, Type};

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
    // Also in `cfg_attr(condition, cfg(..))`. Its other uses leave the parameter where it is.
    let is_cfg = |attribute: &&Attribute| match &attribute.meta {
        Meta::List(list) if list.path.is_ident("cfg_attr") => {
            let parts = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated);
            parts.is_ok_and(|parts| parts.iter().skip(1).any(|part| part.path().is_ident("cfg")))
        }
        meta => meta.path().is_ident("cfg"),
    };
    match attributes.iter().find(is_cfg) {
        Some(cfg) => Err(Error::new_spanned(cfg, "#[cfg] does not work on a parameter: put it on the function")),
        None => Ok(()),
    }
}

/// Fails if the type has an `impl Trait`, which no other code can name. `instead` is what to write for it.
pub(crate) fn has_name(ty: &Type, instead: &str) -> Result<()> {
    fn has_impl(tokens: Tokens) -> bool {
        tokens.into_iter().any(|token| match token {
            TokenTree::Ident(name) => name == "impl",
            TokenTree::Group(group) => has_impl(group.stream()),
            _ => false,
        })
    }
    let message = format!("a service is found by its type, so the type needs a name: write {instead} for `impl Trait`");
    match has_impl(ty.to_token_stream()) {
        true => Err(Error::new_spanned(ty, message)),
        false => Ok(()),
    }
}
