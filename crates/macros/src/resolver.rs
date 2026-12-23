//! The expansion of `#[resolver]`: the `impl` as it is, followed by an entry in the list of registrations.
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::{Error, GenericArgument, Ident, ItemImpl, PathArguments, Result, Token, Type};

/// What is in the parentheses of `#[resolver]`.
#[derive(Default)]
struct ResolverArguments {
    /// The fields of the resolver to fill with services.
    services: Vec<Ident>,
}
impl Parse for ResolverArguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut arguments = Self::default();
        while !input.is_empty() {
            arguments.services.push(input.parse()?);
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(arguments)
    }
}

/// The expansion of `#[resolver(arguments)]` on `item`.
///
/// After a mistake, `item` is still there next to the compile error. Without it, an editor would know nothing of
/// the `impl` while somebody types the arguments, and complete nothing in it.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let expanded = syn::parse2(item.clone()).and_then(|item| {
        let ResolverArguments { services } = syn::parse2(arguments)?;
        let registration = registration(&services, &item)?;
        Ok(quote!(#item #registration))
    });
    expanded.unwrap_or_else(|error| {
        let error = error.into_compile_error();
        quote!(#item #error)
    })
}

/// What the trait of a resolver says about it.
struct ResolverTrait<'a> {
    /// The method of `TenantModule` that takes the resolver.
    register: Tokens,
    /// The type argument: the marker of a field, or the type of a node.
    target: &'a Type,
}

/// The trait of `item`. Fails with a compile error for an `impl` that `#[resolver]` cannot register.
fn resolver_trait(item: &ItemImpl) -> Result<ResolverTrait<'_>> {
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
    Ok(ResolverTrait { register, target })
}

/// The code that registers the resolver of `item`: an `inventory` entry that adds it to a module with
/// `with_field`, `with_batch_field`, `with_node` or `with_batch_node`, depending on the trait.
///
/// `services` are the fields of the resolver to fill. Fails with a compile error for other `impl`s.
fn registration(services: &[Ident], item: &ItemImpl) -> Result<Tokens> {
    let ResolverTrait { register, target } = resolver_trait(item)?;
    let resolver = &item.self_ty;
    let (parameter, value) = if services.is_empty() {
        (quote!(_), quote!(#resolver))
    } else {
        (quote!(services), quote!(#resolver { #(#services: services.require(stringify!(#resolver))?),* }))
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

    fn registered(services: &[Ident], item: ItemImpl) -> String {
        registration(services, &item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn each_trait_has_its_kind_of_registration() {
        let names = ["FieldResolver", "BatchFieldResolver", "NodeResolver", "BatchNodeResolver"];
        for (name, method) in names.iter().zip(["with_field", "with_batch_field", "with_node", "with_batch_node"]) {
            let name = Ident::new(name, proc_macro2::Span::call_site());
            let code = registered(&[], parse_quote!(impl api::#name<query::Books> for Books {}));
            assert!(code.contains(&format!("module . {method} :: < query :: Books , _ > (Books)")), "{code}");
        }
    }
    #[test]
    fn other_impls_are_refused() {
        let error = |item| registered(&[], item);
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
