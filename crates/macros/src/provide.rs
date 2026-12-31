//! `#[provide]`: keeps the struct or the function as it is, and adds an entry to the list of providers.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::{Error, FnArg, GenericArgument, Ident, Item, ItemFn, ItemStruct, PathArguments, Result, ReturnType, Type};

use crate::types::{plain, refuse_cfg, refuse_generics, refuse_impl_trait};

const USAGE: &str = "#[provide] needs a struct that has Default, or a function that returns the service";

/// A service as the registration needs it.
struct ProvidedService {
    /// The type that resolvers find the service by: `T`, also if a function returns `Result<Arc<T>>`.
    service_type: Tokens,
    /// The code that makes an `Arc` of that type.
    make_arc: Tokens,
}

/// What `#[provide]` writes for `item`: the item as it is, and the registration of its service. After a mistake, `item`
/// is still there next to the compile error, so that code which uses it does not fail as well.
pub(crate) fn register_service(arguments: Tokens, item: Tokens) -> Tokens {
    if !arguments.is_empty() {
        let error = Error::new_spanned(arguments, "#[provide] takes no arguments").into_compile_error();
        return quote!(#item #error);
    }
    let registration = match read_service(item.clone()) {
        Ok(service) => write_registration(&service),
        Err(error) => error.into_compile_error(),
    };
    quote!(#item #registration)
}

fn read_service(item: Tokens) -> Result<ProvidedService> {
    match syn::parse2(item) {
        Ok(Item::Struct(item)) => {
            validate_struct(&item)?;
            Ok(service_of_struct(&item.ident))
        }
        Ok(Item::Fn(item)) => {
            let function = validate_function(&item)?;
            Ok(service_of_function(&function))
        }
        _ => Err(Error::new(Span::call_site(), USAGE)),
    }
}

/// All that can be wrong with a struct.
fn validate_struct(item: &ItemStruct) -> Result<()> {
    if !item.generics.params.is_empty() {
        let message = "#[provide] cannot make a generic struct: write a function that returns it";
        return Err(Error::new_spanned(&item.generics, message));
    }
    Ok(())
}

/// A struct is made with `Default`.
fn service_of_struct(name: &Ident) -> ProvidedService {
    ProvidedService {
        service_type: quote!(#name),
        make_arc: quote!(::std::sync::Arc::new(<#name as ::core::default::Default>::default())),
    }
}

/// A function that passed `validate_function`, so it can make a service.
struct ProviderFunction<'a> {
    name: &'a Ident,
    /// How many services it takes. The compiler knows from the function which type each of them has.
    parameter_count: usize,
    /// `T` or `Arc<T>`, also in a `Result`.
    return_type: &'a Type,
}

/// All that can be wrong with a function. No code is written here.
fn validate_function(function: &ItemFn) -> Result<ProviderFunction<'_>> {
    let signature = &function.sig;
    if let Some(asyncness) = &signature.asyncness {
        let message = "a function with #[provide] cannot be async: modules are put together before anything runs";
        return Err(Error::new_spanned(asyncness, message));
    }
    refuse_generics(&signature.generics, "a function with #[provide] cannot be generic")?;
    let ReturnType::Type(_, return_type) = &signature.output else {
        return Err(Error::new_spanned(signature, USAGE));
    };
    refuse_impl_trait(return_type, "`Arc<dyn Trait>`")?;
    for parameter in &signature.inputs {
        check_parameter(parameter)?;
    }
    Ok(ProviderFunction { name: &signature.ident, parameter_count: signature.inputs.len(), return_type })
}

/// A function is called with a service for each parameter. An error that it returns is passed on.
fn service_of_function(function: &ProviderFunction) -> ProvidedService {
    let ProviderFunction { name, parameter_count, return_type } = *function;
    let services = vec![quote!(__injector.require_for(stringify!(#name))?); parameter_count];
    let mut call = quote!(#name(#(#services),*));
    let mut returned = return_type;
    if let Some(success) = type_inside(returned, "Result") {
        call = quote!(#call.map_err(|__error| __injector.failed(stringify!(#name), __error.into()))?);
        returned = success;
    }
    if let Some(service) = type_inside(returned, "Arc") {
        return ProvidedService { service_type: quote!(#service), make_arc: call };
    }
    ProvidedService { service_type: quote!(#returned), make_arc: quote!(::std::sync::Arc::new(#call)) }
}

/// Fails if the parameter cannot be given a service.
fn check_parameter(parameter: &FnArg) -> Result<()> {
    let FnArg::Typed(parameter) = parameter else {
        return Err(Error::new_spanned(parameter, "#[provide] needs a function outside an impl"));
    };
    if matches!(plain(&parameter.ty), Type::Reference(_)) {
        return Err(Error::new_spanned(&parameter.ty, "a service that another one is made of is an `Arc<T>`"));
    }
    refuse_impl_trait(&parameter.ty, "`Arc<dyn Trait>`")?;
    refuse_cfg(&parameter.attrs)
}

/// `Inner` if `rust_type` is written as `name<Inner>`, also with a path in front, such as `std::sync::Arc<Inner>`.
fn type_inside<'a>(rust_type: &'a Type, name: &str) -> Option<&'a Type> {
    let Type::Path(path) = plain(rust_type) else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != name {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    let GenericArgument::Type(inner) = arguments.args.first()? else { return None };
    Some(inner)
}

/// The entry in the list of providers.
fn write_registration(service: &ProvidedService) -> Tokens {
    let ProvidedService { service_type, make_arc } = service;
    // The names with `__` cannot be those of a constant, which would be compared instead of set. A deprecated service is
    // reported where it is declared, and not again here.
    quote! {
        #[allow(deprecated)]
        const _: () = { ::cortenql::module::runtime::registration::inventory::submit! {
            ::cortenql::module::runtime::registration::Provider::new(
                ::cortenql::module::runtime::__cortenql_code_location!(),
                || ::core::any::TypeId::of::<#service_type>(),
                || ::core::any::type_name::<#service_type>(),
                |__injector| {
                    // Not used by a struct or a function without parameters.
                    let _ = __injector;
                    let __service: ::std::sync::Arc<#service_type> = #make_arc;
                    ::core::result::Result::Ok(::std::boxed::Box::new(__service))
                },
            )
        } };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the attribute adds to `item`.
    fn entry_of(item: &str) -> String {
        let item: Tokens = item.parse().unwrap();
        let code = register_service(Tokens::new(), item.clone()).to_string();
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
        let code = register_service(
            quote!(films),
            quote!(
                struct Films;
            ),
        )
        .to_string();
        assert!(code.contains("#[provide] takes no arguments"), "{code}");
    }
}
