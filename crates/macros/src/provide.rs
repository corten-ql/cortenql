//! The expansion of `#[provide]`: the struct or the function as it is, followed by an entry in the list of providers.
use proc_macro2::{Span, TokenStream as Tokens, TokenTree};
use quote::{quote, ToTokens};
use syn::{Error, FnArg, GenericArgument, Item, PathArguments, Result, ReturnType, Type};

use crate::types::{always_there, only_lifetimes, plain};

/// The expansion of `#[provide]` on `item`. After a mistake, `item` is still there next to the compile error, so
/// that code which uses it does not fail as well.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let entry = entry(arguments, item.clone()).unwrap_or_else(Error::into_compile_error);
    quote!(#item #entry)
}

/// `Inner` if `ty` is written as `name<Inner>`, also with a path in front, such as `std::sync::Arc<Inner>`.
fn inside<'a>(ty: &'a Type, name: &str) -> Option<&'a Type> {
    let Type::Path(path) = plain(ty) else { return None };
    let segment = path.path.segments.last().filter(|segment| segment.ident == name)?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    match arguments.args.first() {
        Some(GenericArgument::Type(inner)) => Some(inner),
        _ => None,
    }
}

/// Fails if the type has an `impl Trait`, which no other code can name.
fn has_name(ty: &Type) -> Result<()> {
    fn has_impl(tokens: Tokens) -> bool {
        tokens.into_iter().any(|token| match token {
            TokenTree::Ident(name) => name == "impl",
            TokenTree::Group(group) => has_impl(group.stream()),
            _ => false,
        })
    }
    let message = "a service is found by its type, so the type needs a name: write `Arc<dyn Trait>` for `impl Trait`";
    match has_impl(ty.to_token_stream()) {
        true => Err(Error::new_spanned(ty, message)),
        false => Ok(()),
    }
}

/// The entry for `item`: the type of the service, and the code that makes an `Arc` of it.
///
/// A struct is made with `Default`. A function is called with a service for each parameter. It returns `T` or
/// `Arc<T>`, also in a `Result`, and the service is found as `T`.
fn entry(arguments: Tokens, item: Tokens) -> Result<Tokens> {
    if !arguments.is_empty() {
        return Err(Error::new_spanned(arguments, "#[provide] takes no arguments"));
    }
    let usage = "#[provide] needs a struct that has Default, or a function that returns the service";
    let (service, value) = match syn::parse2(item).map_err(|_| Error::new(Span::call_site(), usage))? {
        Item::Struct(item) => {
            if !item.generics.params.is_empty() {
                let message = "#[provide] cannot make a generic struct: write a function that returns it";
                return Err(Error::new_spanned(&item.generics, message));
            }
            let name = &item.ident;
            (quote!(#name), quote!(::std::sync::Arc::new(<#name as ::core::default::Default>::default())))
        }
        Item::Fn(item) => {
            let signature = &item.sig;
            if let Some(asyncness) = &signature.asyncness {
                let message =
                    "a function with #[provide] cannot be async: modules are put together before anything runs";
                return Err(Error::new_spanned(asyncness, message));
            }
            only_lifetimes(&signature.generics, "a function with #[provide] cannot be generic")?;
            let ReturnType::Type(_, output) = &signature.output else {
                return Err(Error::new_spanned(signature, usage));
            };
            has_name(output)?;
            let name = &signature.ident;
            let arguments = signature.inputs.iter().map(|argument| match argument {
                FnArg::Typed(parameter) if matches!(plain(&parameter.ty), Type::Reference(_)) => {
                    Err(Error::new_spanned(&parameter.ty, "a service that another one is made of is an `Arc<T>`"))
                }
                FnArg::Typed(parameter) => {
                    has_name(&parameter.ty)?;
                    always_there(&parameter.attrs).map(|()| quote!(__injector.require_for(stringify!(#name))?))
                }
                FnArg::Receiver(_) => Err(Error::new_spanned(argument, "#[provide] needs a function outside an impl")),
            });
            let arguments = arguments.collect::<Result<Vec<_>>>()?;
            let call = quote!(#name(#(#arguments),*));
            let (output, call) = match inside(output, "Result") {
                Some(output) => {
                    let failed = quote!(|__error| __injector.failed(stringify!(#name), __error.into()));
                    (output, quote!(#call.map_err(#failed)?))
                }
                None => (&**output, call),
            };
            match inside(output, "Arc") {
                Some(service) => (quote!(#service), call),
                None => (quote!(#output), quote!(::std::sync::Arc::new(#call))),
            }
        }
        _ => return Err(Error::new(Span::call_site(), usage)),
    };
    // The names with `__` cannot be those of a constant, which would be compared instead of set. A deprecated service is
    // reported where it is declared, and not again here.
    Ok(quote! {
        #[allow(deprecated)]
        const _: () = { ::cortenql::module::runtime::registration::inventory::submit! {
            ::cortenql::module::runtime::registration::Provider::new(
                ::cortenql::module::runtime::__cortenql_registration_path!(),
                || ::core::any::TypeId::of::<#service>(),
                || ::core::any::type_name::<#service>(),
                |__injector| {
                    // Not used by a struct or a function without parameters.
                    let _ = __injector;
                    let __service: ::std::sync::Arc<#service> = #value;
                    ::core::result::Result::Ok(::std::boxed::Box::new(__service))
                },
            )
        } };
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expansion of the attribute on `item`, without the item itself.
    fn entry_of(item: &str) -> String {
        let item: Tokens = item.parse().unwrap();
        let code = expand(Tokens::new(), item.clone()).to_string();
        code.strip_prefix(&item.to_string()).unwrap_or_else(|| panic!("{code}")).to_owned()
    }

    #[test]
    fn a_struct_is_made_with_default() {
        let code = entry_of("struct Films(Vec<String>);");
        assert!(code.contains("TypeId :: of :: < Films > ()"), "{code}");
        assert!(code.contains("Arc < Films > = :: std :: sync :: Arc :: new (< Films as"), "{code}");
    }

    #[test]
    fn a_function_is_called_with_a_service_for_each_parameter() {
        for (item, service, value) in [
            ("fn films() -> Films { todo!() }", "Films", ":: std :: sync :: Arc :: new (films ())"),
            ("fn films() -> Result<Films> { todo!() }", "Films", ":: std :: sync :: Arc :: new (films () . map_err (| __error | __injector . failed (stringify ! (films) , __error . into ())) ?)"),
            ("fn client() -> Arc<dyn Client> { todo!() }", "dyn Client", "client ()"),
            ("fn client() -> cortenql::Result<sync::Arc<dyn Client>> { todo!() }", "dyn Client", "client () . map_err (| __error | __injector . failed (stringify ! (client) , __error . into ())) ?"),
        ] {
            let code = entry_of(item);
            assert!(code.contains(&format!("TypeId :: of :: < {service} > ()")), "{code}");
            assert!(code.contains(&format!("Arc < {service} > = {value} ;")), "{code}");
        }
        let code = entry_of("fn cast(films: Arc<Films>, people: Arc<People>) -> Cast { todo!() }");
        let argument = "__injector . require_for (stringify ! (cast)) ?";
        assert!(code.contains(&format!("cast ({argument} , {argument})")), "{code}");
    }

    #[test]
    fn mistakes_keep_the_item() {
        for (item, message) in [
            ("const FILMS: u32 = 1;", "#[provide] needs a struct that has Default, or a function"),
            ("struct Films<T>(T);", "#[provide] cannot make a generic struct"),
            ("async fn films() -> Films { todo!() }", "cannot be async"),
            ("fn films<T>() -> Films { todo!() }", "cannot be generic"),
            ("fn cast(films: &Films) -> Cast { todo!() }", "is an `Arc<T>`"),
            ("fn clock() -> Result<impl Clock> { todo!() }", "write `Arc<dyn Trait>` for `impl Trait`"),
            ("fn cast(clock: Arc<impl Clock>) -> Cast { todo!() }", "write `Arc<dyn Trait>` for `impl Trait`"),
            ("fn films() {}", "#[provide] needs a struct that has Default, or a function"),
        ] {
            let code = entry_of(item);
            assert!(code.contains("compile_error") && code.contains(message), "{code}");
        }
        let code = expand(
            quote!(films),
            quote!(
                struct Films;
            ),
        )
        .to_string();
        assert!(code.contains("#[provide] takes no arguments"), "{code}");
    }
}
