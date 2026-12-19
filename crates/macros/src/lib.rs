//! The `#[resolver]` attribute, which registers a resolver so that `tenant_module!` finds it.
//!
//! Use it from the `viaduct` crate: the code it generates refers to `::viaduct::tenant_runtime`, so a crate
//! that uses the attribute needs `viaduct` as a dependency.
use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{parse_macro_input, Error, GenericArgument, Ident, ItemImpl, PathArguments, Result, Token};

/// Registers a resolver, so that `tenant_module!` finds it. Goes on the `impl` of `FieldResolver`,
/// `BatchFieldResolver`, `NodeResolver` or `BatchNodeResolver`.
///
/// Without arguments, the resolver must be a unit struct. With arguments, the names in parentheses are the
/// fields of the struct, and they must be all of its fields. Each gets the service of its type from the
/// `Services` that `tenant_module!` is called with, and `tenant_module!` fails if one is missing.
///
/// The `impl` itself is not changed. The attribute adds an entry to a list that the linker collects, with the
/// path of the Rust module, so that `tenant_module!` can take the resolvers of its module.
///
/// It is a compile error to use it on anything other than an `impl` of one of the four traits with one type
/// argument, or on a generic `impl`. Register a generic resolver with the methods of `TenantModule` instead.
///
/// ```ignore
/// // A resolver without dependencies:
/// struct Greeting;
/// #[resolver]
/// impl FieldResolver<query::Greeting> for Greeting {
///     async fn resolve(&self, _: FieldContext<query::Greeting>) -> Result<Option<String>> {
///         Ok(Some("Hello, World!".into()))
///     }
/// }
///
/// // A resolver that gets the database of its module:
/// struct CreateUser {
///     database: Arc<Database>,
/// }
/// #[resolver(database)]
/// impl FieldResolver<mutation::CreateUser> for CreateUser {
///     async fn resolve(&self, ctx: FieldContext<mutation::CreateUser>) -> Result<User> {
///         let input = ctx.arguments().input()?;
///         let id = self.database.add(&input.firstname()?, &input.lastname()?);
///         ctx.node_ref(&GlobalID::new(id))
///     }
/// }
///
/// pub fn module(database: Arc<Database>) -> Result<TenantModule> {
///     tenant_module!("users", Services::default().with(database))
/// }
/// ```
#[proc_macro_attribute]
pub fn resolver(services: TokenStream, item: TokenStream) -> TokenStream {
    let services = parse_macro_input!(services with Punctuated::<Ident, Token![,]>::parse_terminated);
    let item = parse_macro_input!(item as ItemImpl);
    let registration = registration(services, &item).unwrap_or_else(Error::into_compile_error);
    quote!(#item #registration).into()
}

/// The code that registers the resolver of `item`: an `inventory` entry that adds it to a module with
/// `with_field`, `with_batch_field`, `with_node` or `with_batch_node`, depending on the trait.
///
/// `services` are the fields of the resolver to fill. Fails with a compile error for other `impl`s.
fn registration(services: Punctuated<Ident, Token![,]>, item: &ItemImpl) -> Result<Tokens> {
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
        ::viaduct::tenant_runtime::registration::inventory::submit! {
            ::viaduct::tenant_runtime::registration::Registration::new(module_path!(), |module, #parameter| {
                Ok(module.#register::<#target, _>(#value))
            })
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
}
