//! The expansion of `#[resolver]`: the `impl` as it is, followed by an entry in the list of registrations.
//! `#[inject]` generates nothing itself. It moves to a place where `#[resolver]` finds it.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{parse_quote, Attribute, Error, GenericArgument, Ident, ItemImpl, PathArguments, Result, Token, Type};

/// What is in the parentheses of `#[resolver]`.
#[derive(Default)]
struct ResolverArguments {
    /// The fields of the resolver to fill with services: the older form of `#[inject]`.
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
    let mut item: ItemImpl = match syn::parse2(item.clone()) {
        Ok(item) => item,
        Err(error) => return with_error(item, error),
    };
    // Compilers expand the attributes of an item from the top, so an `#[inject]` below is still there.
    let (inject, others) = item.attrs.drain(..).partition(|attribute| is_named(attribute, "inject"));
    item.attrs = others;
    match generated(arguments, inject, &item) {
        Ok(generated) => quote!(#item #generated),
        Err(error) => with_error(quote!(#item), error),
    }
}

/// The expansion of `#[inject(fields)]` on `item`, if it is above `#[resolver]`: the attribute moves below it.
pub(crate) fn expand_inject(fields: Tokens, item: Tokens) -> Tokens {
    let mut resolver: ItemImpl = match syn::parse2(item.clone()) {
        Ok(resolver) => resolver,
        Err(error) => return with_error(item, error),
    };
    let Some(position) = resolver.attrs.iter().position(|attribute| is_named(attribute, "resolver")) else {
        let message = "#[inject] goes together with #[resolver], under that name, on the impl of a resolver";
        return with_error(item, Error::new(Span::call_site(), message));
    };
    resolver.attrs.insert(position + 1, parse_quote!(#[::cortenql::inject(#fields)]));
    quote!(#resolver)
}

fn with_error(item: Tokens, error: Error) -> Tokens {
    let error = error.into_compile_error();
    quote!(#item #error)
}

/// Whether the attribute has this name, also with a path in front, such as `cortenql::inject`.
fn is_named(attribute: &Attribute, name: &str) -> bool {
    attribute.path().segments.last().is_some_and(|segment| segment.ident == name)
}

/// What `#[resolver]` adds to `item`.
fn generated(arguments: Tokens, inject: Vec<Attribute>, item: &ItemImpl) -> Result<Tokens> {
    let ResolverArguments { mut services } = syn::parse2(arguments)?;
    let mut import = quote!();
    if let Some(second) = inject.get(1) {
        return Err(Error::new_spanned(second, "a resolver has one #[inject], with all its fields"));
    }
    if let Some(inject) = inject.first() {
        if let Some(service) = services.first() {
            return Err(Error::new_spanned(service, "this field belongs into the #[inject] of the resolver"));
        }
        services = inject.parse_args_with(Punctuated::<_, Token![,]>::parse_terminated)?.into_iter().collect();
        if services.is_empty() {
            return Err(Error::new_spanned(inject, "#[inject] needs the names of fields, as in #[inject(database)]"));
        }
        // The compiler does not see the attribute anymore, and would call an import of it unused.
        let path = inject.path();
        import = quote_spanned!(path.span()=> const _: () = { #[allow(unused_imports)] use #path as _; };);
    }
    let registration = registration(&services, item)?;
    Ok(quote!(#registration #import))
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
        // Also right for a unit struct. If there are fields, the compiler says which ones are missing.
        (quote!(_), quote!(#resolver {}))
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
    use super::*;

    fn registered(services: &[Ident], item: ItemImpl) -> String {
        registration(services, &item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn each_trait_has_its_kind_of_registration() {
        let names = ["FieldResolver", "BatchFieldResolver", "NodeResolver", "BatchNodeResolver"];
        for (name, method) in names.iter().zip(["with_field", "with_batch_field", "with_node", "with_batch_node"]) {
            let name = Ident::new(name, Span::call_site());
            let code = registered(&[], parse_quote!(impl api::#name<query::Books> for Books {}));
            assert!(code.contains(&format!("module . {method} :: < query :: Books , _ > (Books {{ }})")), "{code}");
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
    #[test]
    fn inject_fills_the_fields_on_either_side_of_resolver() {
        let resolver = quote!(impl NodeResolver<Book> for BookNode {});
        let services = "BookNode { books : services . require (stringify ! (BookNode)) ? }";
        let older = expand(quote!(books), resolver.clone()).to_string();
        assert!(older.contains(services), "{older}");
        for inject in [quote!(#[inject(books)]), quote!(#[cortenql::inject(books,)])] {
            let code = expand(quote!(), quote!(#inject #resolver)).to_string();
            assert!(code.starts_with(&older), "{code}");
        }
        // Above, it moves below and leaves the rest to `#[resolver]`.
        let moved = expand_inject(quote!(books), quote!(#[cortenql::resolver] #[allow(unused)] #resolver));
        let expected = quote!(#[cortenql::resolver] #[::cortenql::inject(books)] #[allow(unused)] #resolver);
        assert_eq!(expected.to_string(), moved.to_string());
    }
    #[test]
    fn mistakes_with_inject() {
        let resolver = quote!(impl NodeResolver<Book> for BookNode {});
        let alone = expand_inject(quote!(books), resolver.clone());
        let expand = |arguments, inject| expand(arguments, quote!(#inject #resolver));
        for (code, message) in [
            (alone, "#[inject] goes together with #[resolver]"),
            (expand(quote!(books), quote!(#[inject(authors)])), "belongs into the #[inject]"),
            (expand(quote!(), quote!(#[inject(books)] #[inject(authors)])), "a resolver has one #[inject]"),
            (expand(quote!(), quote!(#[inject()])), "needs the names of fields"),
        ] {
            let code = code.to_string();
            assert!(code.starts_with(&resolver.to_string()) && code.contains(message), "{code}");
        }
    }
}
