//! How the attributes read the types that somebody wrote.
use proc_macro2::{TokenStream as Tokens, TokenTree};
use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::{Attribute, Error, GenericParam, Generics, Meta, Result, Token, Type};

/// The type without parentheses, and without the invisible group that a type has if it is a `$name:ty` of a
/// `macro_rules!`.
pub(crate) fn plain(rust_type: &Type) -> &Type {
    match rust_type {
        Type::Group(group) => plain(&group.elem),
        Type::Paren(paren) => plain(&paren.elem),
        rust_type => rust_type,
    }
}

/// Fails with `message` if there is a type or a constant among the generics. Lifetimes change nothing for a call.
pub(crate) fn refuse_generics(generics: &Generics, message: &str) -> Result<()> {
    for parameter in &generics.params {
        if !matches!(parameter, GenericParam::Lifetime(_)) {
            return Err(Error::new_spanned(generics, message));
        }
    }
    Ok(())
}

/// Fails if a parameter with these attributes is only there in some builds. The attribute that is expanded cannot know
/// in which.
pub(crate) fn refuse_cfg(attributes: &[Attribute]) -> Result<()> {
    for attribute in attributes {
        if is_cfg(attribute) {
            return Err(Error::new_spanned(attribute, "#[cfg] does not work on a parameter: put it on the function"));
        }
    }
    Ok(())
}

/// Whether the attribute is a `cfg`, also in `cfg_attr(condition, cfg(..))`. The other uses of `cfg_attr` leave the
/// parameter where it is.
fn is_cfg(attribute: &Attribute) -> bool {
    if attribute.path().is_ident("cfg") {
        return true;
    }
    if !attribute.path().is_ident("cfg_attr") {
        return false;
    }
    let Ok(parts) = attribute.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else { return false };
    // The first part is the condition.
    parts.iter().skip(1).any(|part| part.path().is_ident("cfg"))
}

/// Fails if the type has an `impl Trait`, which no other code can name. `instead` is what to write for it.
pub(crate) fn refuse_impl_trait(rust_type: &Type, instead: &str) -> Result<()> {
    if has_impl(rust_type.to_token_stream()) {
        let message =
            format!("a service is found by its type, so the type needs a name: write {instead} for `impl Trait`");
        return Err(Error::new_spanned(rust_type, message));
    }
    Ok(())
}

/// Whether the word `impl` is anywhere in the code.
fn has_impl(tokens: Tokens) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Ident(name) => name == "impl",
        TokenTree::Group(group) => has_impl(group.stream()),
        _ => false,
    })
}
