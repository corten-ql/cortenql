//! The expansion of `#[resolver]`: the `impl` as it is, followed by an entry in the list of registrations.
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Error, GenericArgument, Ident, ItemImpl, PathArguments, Result, Token};

/// The expansion of `#[resolver(arguments)]` on `item`.
///
/// After a mistake, `item` is still there next to the compile error. Without it, an editor would know nothing of
/// the `impl` while somebody types the arguments, and complete nothing in it.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let registration = syn::parse2(item.clone()).and_then(|item| {
        let services = Punctuated::parse_terminated.parse2(arguments)?;
        registration(services, &item)
    });
    let registration = registration.unwrap_or_else(Error::into_compile_error);
    quote!(#item #registration)
}

/// The code that registers the resolver of `item`: an `inventory` entry that adds it to a module with
/// `with_field`, `with_batch_field`, `with_node` or `with_batch_node`, depending on the trait.
///
/// `services` are the fields of the resolver to fill. Fails with a compile error for other `impl`s.
pub(crate) fn registration(services: Punctuated<Ident, Token![,]>, item: &ItemImpl) -> Result<Tokens> {
    let usage = "#[resolver] needs an impl of FieldResolver, BatchFieldResolver, NodeResolver or BatchNodeResolver";
    let Some(resolver_trait) = item.trait_.as_ref().and_then(|(_, path, _)| path.segments.last()) else {
        return Err(Error::new_spanned(&item.self_ty, usage));
    };
    let register = match resolver_trait.ident.to_string().as_str() {
        "FieldResolver" => quote!(with_field),
        "BatchFieldResolver" => quote!(with_batch_field),
        "NodeResolver" => quote!(with_node),
        "BatchNodeResolver" => quote!(with_batch_node),
        _ => return Err(Error::new_spanned(resolver_trait, usage)),
    };
    let target = match &resolver_trait.arguments {
        PathArguments::AngleBracketed(arguments) => match arguments.args.first() {
            Some(GenericArgument::Type(target)) if arguments.args.len() == 1 => target,
            _ => return Err(Error::new_spanned(resolver_trait, usage)),
        },
        _ => return Err(Error::new_spanned(resolver_trait, usage)),
    };
    if !item.generics.params.is_empty() {
        let message = "a generic resolver cannot be registered by #[resolver], use TenantModule instead";
        return Err(Error::new_spanned(&item.generics, message));
    }
    let resolver = &item.self_ty;
    let (parameter, value) = if services.is_empty() {
        (quote!(_), quote!(#resolver))
    } else {
        let names = services.iter();
        (quote!(services), quote!(#resolver { #(#names: services.require(stringify!(#resolver))?),* }))
    };
    Ok(quote! {
        ::cortenql::tenant_runtime::registration::inventory::submit! {
            ::cortenql::tenant_runtime::registration::Registration::new(
                ::cortenql::tenant_runtime::__cortenql_registration_path!(),
                |module, #parameter| Ok(module.#register::<#target, _>(#value)),
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::*;

    fn registered(services: Punctuated<Ident, Token![,]>, item: ItemImpl) -> String {
        registration(services, &item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn each_trait_has_its_kind_of_registration() {
        let names = ["FieldResolver", "BatchFieldResolver", "NodeResolver", "BatchNodeResolver"];
        for (name, method) in names.iter().zip(["with_field", "with_batch_field", "with_node", "with_batch_node"]) {
            let name = Ident::new(name, proc_macro2::Span::call_site());
            let code = registered(parse_quote!(), parse_quote!(impl api::#name<query::Books> for Books {}));
            assert!(code.contains(&format!("module . {method} :: < query :: Books , _ > (Books)")), "{code}");
        }
    }
    #[test]
    fn other_impls_are_refused() {
        let error = |item| registered(parse_quote!(), item);
        assert!(error(parse_quote!(impl Books {})).starts_with("#[resolver] needs an impl of"));
        assert!(error(parse_quote!(impl Clone for Books {})).starts_with("#[resolver] needs an impl of"));
        assert!(error(parse_quote!(impl FieldResolver for Books {})).starts_with("#[resolver] needs an impl of"));
        let generic = error(parse_quote!(
            impl<T> FieldResolver<T> for Books {}
        ));
        assert!(generic.starts_with("a generic resolver"), "{generic}");
    }
    #[test]
    fn the_impl_stays_after_a_mistake() {
        let item = quote!(impl FieldResolver<query::Books> for Books { fn body() {} });
        for arguments in [quote!(first second), quote!(= "text")] {
            let code = expand(arguments, item.clone()).to_string();
            assert!(code.starts_with(&item.to_string()) && code.contains("compile_error"), "{code}");
        }
        let code = expand(
            quote!(),
            quote!(
                struct Books;
            ),
        )
        .to_string();
        assert!(code.starts_with("struct Books ;") && code.contains("expected `impl`"), "{code}");
    }
}
