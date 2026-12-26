//! The expansion of `#[resolver]` on an async function: the function as it is, followed by a hidden struct with its
//! services, which implements the trait of the resolver by calling the function, and by an entry in the list of
//! registrations.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Error, FnArg, GenericArgument, Index, Item, ItemFn, PathArguments, PathSegment, Result, ReturnType, Type};

use crate::resolver::{Requires, ResolverArguments};
use crate::types::{always_there, has_name, only_lifetimes, plain};

/// The last name of a path with one type as its argument, and that type: `FieldContext` and `query::Books`.
fn generic(ty: &Type) -> Option<(&PathSegment, &Type)> {
    let Type::Path(path) = plain(ty) else { return None };
    let segment = path.path.segments.last()?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    match arguments.args.first()? {
        GenericArgument::Type(argument) if arguments.args.len() == 1 => Some((segment, argument)),
        _ => None,
    }
}

/// What a function with this first parameter resolves.
struct Kind<'a> {
    /// The trait that the function stands for, without its type argument, and the method of the trait.
    resolver_trait: Tokens,
    method: Tokens,
    /// The method of `Resolvers` that takes the resolver.
    register: Tokens,
    /// The type argument: the marker of a field, or the type of a node.
    target: &'a Type,
    requires: Requires,
}
impl<'a> Kind<'a> {
    fn of(context: &'a Type) -> Option<Self> {
        const NODE: Requires = Requires::Nothing("a node");
        let (context, target) = generic(context)?;
        let (resolver_trait, method, register, requires) = match context.ident.to_string().as_str() {
            "FieldContext" => (quote!(FieldResolver), quote!(resolve), quote!(with_field), Requires::Fields),
            "BatchFieldContext" => {
                (quote!(BatchFieldResolver), quote!(batch_resolve), quote!(with_batch_field), Requires::Fields)
            }
            "SubscriptionContext" => (
                quote!(SubscriptionResolver),
                quote!(subscribe),
                quote!(with_subscription),
                Requires::Nothing("a subscription"),
            ),
            "NodeContext" => (quote!(NodeResolver), quote!(resolve), quote!(with_node), NODE),
            "BatchNodeContext" => (quote!(BatchNodeResolver), quote!(batch_resolve), quote!(with_batch_node), NODE),
            _ => return None,
        };
        Some(Self { resolver_trait, method, register, target, requires })
    }
}

/// The type of the field for a parameter that is a service, and how the field `member` is passed to the function.
fn service(ty: &Type, member: &Index) -> Result<(Tokens, Tokens)> {
    has_name(ty, "`&dyn Trait` or `Arc<dyn Trait>`")?;
    match plain(ty) {
        Type::Reference(reference) if reference.mutability.is_none() => {
            if let Some(lifetime) = reference.lifetime.as_ref().filter(|lifetime| lifetime.ident == "static") {
                let message = "a resolver borrows a service for one call: take `&T`, or `Arc<T>` to keep it for longer";
                return Err(Error::new_spanned(lifetime, message));
            }
            let service = plain(&reference.elem);
            if generic(service).is_some_and(|(outer, _)| outer.ident == "Arc") {
                let message =
                    "this looks for a service of the type `Arc<T>`: take `&T`, or `Arc<T>` to keep it for longer";
                return Err(Error::new_spanned(ty, message));
            }
            Ok((quote_spanned!(service.span()=> ::std::sync::Arc<#service>), quote!(&*self.#member)))
        }
        ty if generic(ty).is_some_and(|(outer, _)| outer.ident == "Arc") => {
            Ok((quote!(#ty), quote!(::std::sync::Arc::clone(&self.#member))))
        }
        ty => Err(Error::new_spanned(ty, "a service is shared by all resolvers, so it is a `&T` or an `Arc<T>`")),
    }
}

/// The expansion of `#[resolver(arguments)]` on `item`.
///
/// After a mistake, `item` is still there next to the compile error. Without it, an editor would know nothing of
/// the function while somebody types the arguments, and complete nothing in it.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let expanded = match syn::parse2(item.clone()) {
        Ok(Item::Fn(function)) => expand_function(arguments, &function),
        Ok(_) => Err(Error::new(
            Span::call_site(),
            "#[resolver] goes on an async function. Its first parameter is the context, and the others are services",
        )),
        Err(error) => Err(error),
    };
    expanded.unwrap_or_else(|error| {
        let error = error.into_compile_error();
        quote!(#item #error)
    })
}

fn expand_function(arguments: Tokens, function: &ItemFn) -> Result<Tokens> {
    let signature = &function.sig;
    let name = &signature.ident;
    if signature.asyncness.is_none() {
        return Err(Error::new_spanned(signature.fn_token, "a resolver is an `async fn`"));
    }
    let message = "a generic function cannot be registered by #[resolver], use Resolvers instead";
    only_lifetimes(&signature.generics, message)?;
    let mut parameters = signature.inputs.iter().map(|parameter| match parameter {
        FnArg::Typed(parameter) => always_there(&parameter.attrs).map(|()| &*parameter.ty),
        FnArg::Receiver(_) => Err(Error::new_spanned(parameter, "#[resolver] needs a function outside an impl")),
    });
    let first =
        "the first parameter of a resolver is a `FieldContext<...>` or a `NodeContext<...>`, with `Batch` in front \
        for a field or a type with `@resolver(isBatching: true)`, or a `SubscriptionContext<...>`";
    let context = parameters.next().ok_or_else(|| Error::new_spanned(name, first))??;
    let kind = Kind::of(context).ok_or_else(|| Error::new_spanned(context, first))?;
    let (mut members, mut types, mut values) = (vec![], vec![], vec![]);
    for (position, parameter) in parameters.enumerate() {
        let member = Index::from(position);
        let (ty, value) = service(parameter?, &member)?;
        members.push(member);
        types.push(ty);
        values.push(value);
    }
    let ReturnType::Type(_, output) = &signature.output else {
        return Err(Error::new_spanned(signature, "a resolver returns a result, such as `FieldResult<...>`"));
    };
    let Kind { resolver_trait, method, register, target, requires } = kind;
    let requires = syn::parse2::<ResolverArguments>(arguments)?.requires(target, requires)?;
    let text = name.unraw().to_string();
    let services = if members.is_empty() { quote!(_) } else { quote!(__services) };
    // In a block of its own, so that each function can have a struct with the same name. The names with `__` cannot hide
    // the function, or be hidden by a constant. A deprecated service is reported in the function, and not again here.
    Ok(quote! {
        #function
        #[allow(deprecated)]
        const _: () = {
            struct __Resolver(#(#types),*);
            impl ::cortenql::module::api::resolver::#resolver_trait<#target> for __Resolver {
                fn resolver_name() -> &'static str {
                    ::core::concat!(::core::module_path!(), "::", #text)
                }
                #requires
                async fn #method(&self, __context: #context) -> #output {
                    #name(__context, #(#values),*).await
                }
            }
            ::cortenql::module::runtime::registration::inventory::submit! {
                ::cortenql::module::runtime::registration::Registration::new(
                    ::cortenql::module::runtime::__cortenql_registration_path!(),
                    |__module, #services| ::core::result::Result::Ok(__module.#register::<#target, _>(
                        __Resolver { #(#members: __services.require(#text)?),* }
                    )),
                )
            }
        };
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn expanded(function: ItemFn) -> String {
        expand_function(quote!(), &function).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn the_function_stays_and_a_struct_calls_it() {
        let function: ItemFn = parse_quote! {
            async fn books(_: FieldContext<query::Books>, all: &Books, names: Arc<dyn Names>) -> Result<i32> { Ok(1) }
        };
        let code = expand(quote!(object = "id"), quote!(#function)).to_string();
        let api = quote!(::cortenql::module::api::resolver);
        let block = quote! {
            struct __Resolver(::std::sync::Arc<Books>, Arc<dyn Names>);
            impl #api::FieldResolver<query::Books> for __Resolver {
                fn resolver_name() -> &'static str {
                    ::core::concat!(::core::module_path!(), "::", "books")
                }
                fn requires(&self) -> #api::Requirements<<query::Books as #api::ResolverField>::Arguments> {
                    const _: () = #api::can_require_fields::<query::Books>();
                    #api::Requirements::default().and_object("id")
                }
                async fn resolve(&self, __context: FieldContext<query::Books>) -> Result<i32> {
                    books(__context, &*self.0, ::std::sync::Arc::clone(&self.1)).await
                }
            }
        };
        assert!(
            code.starts_with(&format!("{} # [allow (deprecated)] const _ : () = {{ {block}", quote!(#function))),
            "{code}"
        );
        assert!(code.contains(r#"__Resolver { 0 : __services . require ("books") ? , 1 : __services"#), "{code}");
    }
    #[test]
    fn the_first_parameter_decides_about_the_trait() {
        for (context, expected, register) in [
            (quote!(FieldContext<query::Books>), "FieldResolver < query :: Books > for", "with_field"),
            (quote!(BatchFieldContext<query::Books>), "BatchFieldResolver < query :: Books > for", "with_batch_field"),
            (quote!(cortenql::prelude::NodeContext<Book>), "NodeResolver < Book > for", "with_node"),
            (quote!(BatchNodeContext<Book>), "BatchNodeResolver < Book > for", "with_batch_node"),
        ] {
            let code = expanded(parse_quote!(async fn books(context: #context) -> Result<i32> {}));
            assert!(code.contains(&format!(":: {expected}")), "{code}");
            assert!(code.contains(&format!("__module . {register} :: <")), "{code}");
        }
    }
    #[test]
    fn a_parameter_can_have_attributes_that_do_not_remove_it() {
        let code = expanded(parse_quote! {
            async fn books(ctx: FieldContext<query::Books>, #[cfg_attr(a, allow(unused))] all: &Books) -> Result<i32> {}
        });
        assert!(code.contains("struct __Resolver"), "{code}");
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
            (quote!(), quote!(impl FieldResolver<query::Books> for Books {}), "goes on an async function"),
        ] {
            let code = expand(arguments, item.clone()).to_string();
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
                "a generic function",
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
