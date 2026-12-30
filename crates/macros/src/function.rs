//! The expansion of `#[resolver]` on an async function: the function as it is, followed by an entry in the list of
//! registrations, which looks up the services and adds a closure that calls the function with them.
//!
//! The second half is for any attribute that registers a function: how its parameters are read, and how the entry is
//! written.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    Error, FnArg, GenericArgument, Ident, Item, ItemFn, PathArguments, PathSegment, Result, ReturnType, Signature, Type,
};

use crate::resolver::{Requires, ResolverArguments};
use crate::types::{plain, refuse_cfg, refuse_generics, refuse_impl_trait};

/// The name and the argument of a type with one type as its argument, such as `FieldContext` and `query::Books` for
/// `FieldContext<query::Books>`. A path in front of the name is left out.
pub(crate) fn split_generic_type(rust_type: &Type) -> Option<(&PathSegment, &Type)> {
    let Type::Path(path) = plain(rust_type) else { return None };
    let segment = path.path.segments.last()?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    match arguments.args.first()? {
        GenericArgument::Type(argument) if arguments.args.len() == 1 => Some((segment, argument)),
        _ => None,
    }
}

/// What a function with this first parameter resolves.
struct Kind<'a> {
    /// The method of `Resolvers` that takes the function.
    register: &'static str,
    /// The type argument: the marker of a field, or the type of a node.
    target: &'a Type,
    requires: Requires,
}
impl<'a> Kind<'a> {
    fn of(context: &'a Type) -> Option<Self> {
        const NODE: Requires = Requires::Nothing("a node");
        let (context, target) = split_generic_type(context)?;
        let (register, requires) = match context.ident.to_string().as_str() {
            "FieldContext" => ("__field", Requires::Fields),
            "BatchFieldContext" => ("__batch_field", Requires::Fields),
            "SubscriptionContext" => ("__subscription", Requires::Nothing("a subscription")),
            "NodeContext" => ("__node", NODE),
            "BatchNodeContext" => ("__batch_node", NODE),
            _ => return None,
        };
        Some(Self { register, target, requires })
    }
}

/// A parameter after the first one: something that the resolver needs, such as a database.
struct Service {
    /// The variable that holds the service in the generated code.
    variable: Ident,
    /// The type of the variable, always an `Arc`.
    variable_type: Tokens,
    /// How the variable is passed to the function: as it is for an `Arc<T>`, or borrowed for a `&T`.
    argument: Tokens,
}
impl Service {
    /// Describes a parameter that `check_service` let through, so it is an `Arc<T>` or a `&T`.
    fn new(position: usize, service_type: &Type) -> Self {
        let variable = format_ident!("__service_{position}");
        match plain(service_type) {
            Type::Reference(reference) => {
                let service = plain(&reference.elem);
                let argument = quote!(&*#variable);
                Self { variable, variable_type: quote_spanned!(service.span()=> ::std::sync::Arc<#service>), argument }
            }
            arc => Self { argument: quote!(#variable), variable_type: quote!(#arc), variable },
        }
    }
}

/// All that can be wrong with the function itself. No code is written here.
fn validate_function(function: &ItemFn) -> Result<(RegisteredFunction<'_>, Requires)> {
    let signature = &function.sig;
    if signature.asyncness.is_none() {
        return Err(Error::new_spanned(signature.fn_token, "a resolver is an `async fn`"));
    }
    refuse_generics(
        &signature.generics,
        "a resolver cannot be generic, because it is for one field or type of the schema",
    )?;

    let wrong_first_parameter =
        "the first parameter of a resolver is a `FieldContext<...>` or a `NodeContext<...>`, with `Batch` in front \
        for a field or a type with `@resolver(isBatching: true)`, or a `SubscriptionContext<...>`";
    let parameters = parameter_types(signature)?;
    let Some((context, service_types)) = parameters.split_first() else {
        return Err(Error::new_spanned(&signature.ident, wrong_first_parameter));
    };
    let Some(kind) = Kind::of(context) else {
        return Err(Error::new_spanned(context, wrong_first_parameter));
    };
    check_services(service_types)?;

    let ReturnType::Type(_, output) = &signature.output else {
        return Err(Error::new_spanned(signature, "a resolver returns a result, such as `FieldResult<...>`"));
    };
    let Kind { register, target, requires } = kind;
    let name = &signature.ident;
    Ok((RegisteredFunction { name, register, target, service_types: service_types.to_vec(), output }, requires))
}

/// Fails if one of the parameters after the context cannot be given a service.
pub(crate) fn check_services(types: &[&Type]) -> Result<()> {
    for service_type in types {
        check_service(service_type)?;
    }
    Ok(())
}

/// Fails if a parameter of this type cannot be given a service: it is neither an `Arc<T>` nor a `&T`.
fn check_service(service_type: &Type) -> Result<()> {
    refuse_impl_trait(service_type, "`&dyn Trait` or `Arc<dyn Trait>`")?;
    let plain_type = plain(service_type);
    if is_arc(plain_type) {
        return Ok(());
    }
    let not_shared = "a service is shared by all calls, so it is a `&T` or an `Arc<T>`";
    let Type::Reference(reference) = plain_type else {
        return Err(Error::new_spanned(plain_type, not_shared));
    };
    if reference.mutability.is_some() {
        return Err(Error::new_spanned(plain_type, not_shared));
    }
    if let Some(lifetime) = &reference.lifetime {
        if lifetime.ident == "static" {
            let message = "the function borrows a service for one call: take `&T`, or `Arc<T>` to keep it for longer";
            return Err(Error::new_spanned(lifetime, message));
        }
    }
    if is_arc(&reference.elem) {
        let message = "this looks for a service of the type `Arc<T>`: take `&T`, or `Arc<T>` to keep it for longer";
        return Err(Error::new_spanned(service_type, message));
    }
    Ok(())
}

fn is_arc(rust_type: &Type) -> bool {
    split_generic_type(rust_type).is_some_and(|(outer, _)| outer.ident == "Arc")
}

/// The type of each parameter.
pub(crate) fn parameter_types(signature: &Signature) -> Result<Vec<&Type>> {
    let mut types = vec![];
    for parameter in &signature.inputs {
        match parameter {
            FnArg::Typed(parameter) => {
                refuse_cfg(&parameter.attrs)?;
                types.push(&*parameter.ty);
            }
            FnArg::Receiver(_) => {
                return Err(Error::new_spanned(parameter, "the function has to be outside an impl"));
            }
        }
    }
    Ok(types)
}

/// What `#[resolver(arguments)]` writes for `item`: the function as it is, and its registration.
///
/// After a mistake, `item` is still there next to the compile error. Without it, an editor would know nothing of
/// the function while somebody types the arguments, and complete nothing in it.
pub(crate) fn register_resolver(arguments: Tokens, item: Tokens) -> Tokens {
    let written = match syn::parse2(item.clone()) {
        Ok(Item::Fn(function)) => write_resolver(arguments, &function),
        Ok(_) => Err(Error::new(
            Span::call_site(),
            "#[resolver] goes on an async function. Its first parameter is the context, and the others are services",
        )),
        Err(error) => Err(error),
    };
    written.unwrap_or_else(|error| {
        let error = error.into_compile_error();
        quote!(#item #error)
    })
}

fn write_resolver(arguments: Tokens, function: &ItemFn) -> Result<Tokens> {
    let (resolver, requires) = validate_function(function)?;
    let arguments = syn::parse2::<ResolverArguments>(arguments)?;
    arguments.check_allowed(requires)?;

    // Everything is allowed from here on: nothing below can fail.
    let requirements = arguments.write_requirements(resolver.target, requires);
    Ok(write_registered(function, &resolver, requirements, false))
}

/// A function that an attribute has checked, so it can be registered.
pub(crate) struct RegisteredFunction<'a> {
    pub name: &'a Ident,
    /// The method of `Resolvers` that takes the function.
    pub register: &'static str,
    /// What it is for, from the type of its first parameter: the marker of a field, or a type.
    pub target: &'a Type,
    /// The types of its other parameters.
    pub service_types: Vec<&'a Type>,
    /// What it returns.
    pub output: &'a Type,
}

/// The function as it is, and its registration. `requirements` is what it needs before it is called.
pub(crate) fn write_registered(
    item: &ItemFn,
    function: &RegisteredFunction,
    requirements: Option<Tokens>,
    is_access_check: bool,
) -> Tokens {
    let registration = write_registration(function, requirements, is_access_check);
    // The names with `__` cannot hide the function, or be hidden by a constant. A deprecated service is reported in the
    // function, and not again here.
    quote! {
        #item
        #[allow(deprecated)]
        const _: () = {
            ::cortenql::module::runtime::registration::inventory::submit! {
                ::cortenql::module::runtime::registration::Registration::new(
                    ::cortenql::module::runtime::__cortenql_code_location!(),
                    #is_access_check,
                    #registration,
                )
            }
        };
    }
}

/// The code that adds the function to the resolvers of its module when the service is built.
fn write_registration(function: &RegisteredFunction, requirements: Option<Tokens>, is_access_check: bool) -> Tokens {
    let RegisteredFunction { name, register, target, service_types, output } = function;
    let mut services = vec![];
    for (position, service_type) in service_types.iter().enumerate() {
        services.push(Service::new(position, service_type));
    }
    let text = name.unraw().to_string();
    let path = quote!(::core::concat!(::core::module_path!(), "::", #text));
    let requirements = requirements.map(|requirements| quote!(#requirements,));
    // At the result of the function, so that the compiler reports a wrong one there.
    let at_result = Span::call_site().located_at(output.span());
    let register = Ident::new(register, at_result);
    let add = quote_spanned!(at_result=> __module.#register::<#target, _, _>);
    if services.is_empty() {
        return quote!(|__module, _| ::core::result::Result::Ok(#add(#path, #requirements #name)));
    }
    let variables: Vec<_> = services.iter().map(|service| &service.variable).collect();
    let types = services.iter().map(|service| &service.variable_type);
    let arguments = services.iter().map(|service| &service.argument);
    let wanted_by = format!("{} {text}", if is_access_check { "The access check" } else { "Resolver" });
    // The closure keeps the services. Each call gets its own `Arc` of them, because its future can outlive the closure.
    quote! {
        |__module, __services| {
            #(let #variables: #types = __services.require(#wanted_by)?;)*
            ::core::result::Result::Ok(#add(#path, #requirements move |__context| {
                #(let #variables = ::std::sync::Arc::clone(&#variables);)*
                async move { #name(__context, #(#arguments),*).await }
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn expanded(function: ItemFn) -> String {
        write_resolver(quote!(), &function).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn the_function_stays_and_a_closure_calls_it() {
        let function: ItemFn = parse_quote! {
            async fn books(_: FieldContext<query::Books>, all: &Books, names: Arc<dyn Names>) -> Result<i32> { Ok(1) }
        };
        let code = register_resolver(quote!(object = "id"), quote!(#function)).to_string();
        let api = quote!(::cortenql::module::api::resolver);
        let register = quote! {
            |__module, __services| {
                let __service_0: ::std::sync::Arc<Books> = __services.require("Resolver books")?;
                let __service_1: Arc<dyn Names> = __services.require("Resolver books")?;
                ::core::result::Result::Ok(__module.__field::<query::Books, _, _>(
                    ::core::concat!(::core::module_path!(), "::", "books"),
                    {
                        const _: () = #api::can_require_fields::<query::Books>();
                        #api::Requirements::default().and_object("id")
                    },
                    move |__context| {
                        let __service_0 = ::std::sync::Arc::clone(&__service_0);
                        let __service_1 = ::std::sync::Arc::clone(&__service_1);
                        async move { books(__context, &*__service_0, __service_1).await }
                    }
                ))
            }
        };
        assert!(code.starts_with(&quote!(#function #[allow(deprecated)] const _: () =).to_string()), "{code}");
        assert!(code.contains(&register.to_string()), "{code}");
    }
    #[test]
    fn the_first_parameter_decides_how_it_is_registered() {
        for (context, expected) in [
            (quote!(FieldContext<query::Books>), "__field :: < query :: Books , _ , _ >"),
            (quote!(BatchFieldContext<query::Books>), "__batch_field :: < query :: Books , _ , _ >"),
            (quote!(SubscriptionContext<subscription::Sold>), "__subscription :: < subscription :: Sold , _ , _ >"),
            (quote!(cortenql::prelude::NodeContext<Book>), "__node :: < Book , _ , _ >"),
            (quote!(BatchNodeContext<Book>), "__batch_node :: < Book , _ , _ >"),
        ] {
            let code = expanded(parse_quote!(async fn books(context: #context) -> Result<i32> {}));
            assert!(code.contains(&format!("__module . {expected}")), "{code}");
        }
    }
    #[test]
    fn a_parameter_can_have_attributes_that_do_not_remove_it() {
        let code = expanded(parse_quote! {
            async fn books(ctx: FieldContext<query::Books>, #[cfg_attr(a, allow(unused))] all: &Books) -> Result<i32> {}
        });
        assert!(code.contains("__service_0 : :: std :: sync :: Arc < Books > ="), "{code}");
    }
    #[test]
    fn the_item_stays_after_a_mistake() {
        let function = quote!(
            async fn books(ctx: FieldContext<query::Books>) -> Result<i32> {
                Ok(1)
            }
        );
        for (arguments, item, message) in [
            (quote!(first second), function, "compile_error"),
            (quote!(), quote!(impl Books {}), "goes on an async function"),
        ] {
            let code = register_resolver(arguments, item.clone()).to_string();
            assert!(code.starts_with(&item.to_string()) && code.contains(message), "{code}");
        }
    }
    #[test]
    fn mistakes() {
        let first = "the first parameter of a resolver is a `FieldContext<...>` or a `NodeContext<...>`, with `Batch` in front \
        for a field or a type with `@resolver(isBatching: true)`";
        for (function, message) in [
            (
                quote!(
                    fn books(ctx: FieldContext<query::Books>) -> Result<i32> {}
                ),
                "is an `async fn`",
            ),
            (
                quote!(
                    async fn books<T>(ctx: FieldContext<T>) -> Result<i32> {}
                ),
                "a resolver cannot be generic",
            ),
            (
                quote!(
                    async fn books() -> Result<i32> {}
                ),
                first,
            ),
            (
                quote!(
                    async fn books(all: &Books) -> Result<i32> {}
                ),
                first,
            ),
            (
                quote!(
                    async fn books(ctx: Vec<FieldContext<query::Books>>) -> Result<i32> {}
                ),
                first,
            ),
            (
                quote!(
                    async fn books(&self, ctx: FieldContext<query::Books>) -> Result<i32> {}
                ),
                "outside an impl",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, all: Books) -> Result<i32> {}
                ),
                "a `&T` or",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, all: &mut Books) -> Result<i32> {}
                ),
                "a `&T` or",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, all: &Arc<Books>) -> Result<i32> {}
                ),
                "take `&T`",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, all: &'static Books) -> Result<i32> {}
                ),
                "borrows a service for one call",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, all: &impl Shelf) -> Result<i32> {}
                ),
                "write `&dyn Trait` or `Arc<dyn Trait>` for `impl Trait`",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, #[cfg(test)] all: &Books) -> Result<i32> {}
                ),
                "#[cfg] does not work on a parameter",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>, #[cfg_attr(a, cfg(b))] all: &Books) -> Result<i32> {
                    }
                ),
                "#[cfg] does not work on a parameter",
            ),
            (
                quote!(
                    async fn books(ctx: FieldContext<query::Books>) {}
                ),
                "returns a result",
            ),
        ] {
            let code = expanded(syn::parse2(function).unwrap());
            assert!(code.contains(message), "{code}");
        }
    }
}
