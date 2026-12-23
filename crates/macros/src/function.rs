//! The expansion of `#[resolver]` on an async function: the function as it is, followed by a hidden struct with its
//! services, which implements the trait of the resolver by calling the function.
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    parse_quote, Attribute, Error, FnArg, GenericArgument, ItemFn, ItemImpl, Member, PathArguments, PathSegment,
    Result, ReturnType, Type,
};

/// The last name of a path with one type as its argument, and that type: `FieldContext` and `query::Books`.
fn generic(ty: &Type) -> Option<(&PathSegment, &Type)> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else { return None };
    match arguments.args.first()? {
        GenericArgument::Type(argument) if arguments.args.len() == 1 => Some((segment, argument)),
        _ => None,
    }
}

/// The trait that a function with this first parameter stands for, and the method of the trait.
fn resolver_trait(context: &Type) -> Option<(Tokens, Tokens)> {
    let (context, target) = generic(context)?;
    let (name, method) = match context.ident.to_string().as_str() {
        "FieldContext" => (quote!(FieldResolver), quote!(resolve)),
        "BatchFieldContext" => (quote!(BatchFieldResolver), quote!(batch_resolve)),
        "NodeContext" => (quote!(NodeResolver), quote!(resolve)),
        "BatchNodeContext" => (quote!(BatchNodeResolver), quote!(batch_resolve)),
        _ => return None,
    };
    Some((quote!(::cortenql::tenant_api::resolver::#name<#target>), method))
}

/// The type of the field for a parameter that is a service, and how the field `member` is passed to the function.
fn service(ty: &Type, member: &Member) -> Result<(Tokens, Tokens)> {
    match ty {
        Type::Reference(reference) if reference.mutability.is_none() => {
            let service = match &*reference.elem {
                Type::Paren(inner) => &*inner.elem,
                service => service,
            };
            Ok((quote_spanned!(service.span()=> ::std::sync::Arc<#service>), quote!(&*self.#member)))
        }
        ty if generic(ty).is_some_and(|(outer, _)| outer.ident == "Arc") => {
            Ok((quote!(#ty), quote!(::std::sync::Arc::clone(&self.#member))))
        }
        ty => Err(Error::new_spanned(ty, "a service is shared by all resolvers, so it is a `&T` or an `Arc<T>`")),
    }
}

/// The expansion of `#[resolver(arguments)]` on `function`.
pub(crate) fn expand(arguments: Tokens, function: &ItemFn) -> Result<Tokens> {
    let signature = &function.sig;
    let name = &signature.ident;
    let is_inject = |it: &&Attribute| it.path().segments.last().is_some_and(|segment| segment.ident == "inject");
    if let Some(inject) = function.attrs.iter().find(is_inject) {
        return Err(Error::new_spanned(inject, NO_INJECT));
    }
    if signature.asyncness.is_none() {
        return Err(Error::new_spanned(signature.fn_token, "a resolver is an `async fn`"));
    }
    if !signature.generics.params.is_empty() {
        let message = "a generic function cannot be registered by #[resolver]";
        return Err(Error::new_spanned(&signature.generics, message));
    }
    let mut parameters = signature.inputs.iter().map(|parameter| match parameter {
        FnArg::Typed(parameter) => Ok(&*parameter.ty),
        FnArg::Receiver(_) => Err(Error::new_spanned(parameter, "#[resolver] needs a function outside an impl")),
    });
    let first =
        "the first parameter of a resolver is a `FieldContext<...>` or a `NodeContext<...>`, with `Batch` in front \
        for a field or a type with `@resolver(isBatching: true)`";
    let context = parameters.next().ok_or_else(|| Error::new_spanned(name, first))??;
    let (resolver_trait, method) = resolver_trait(context).ok_or_else(|| Error::new_spanned(context, first))?;
    let (mut members, mut types, mut values) = (vec![], vec![], vec![]);
    for (position, parameter) in parameters.enumerate() {
        let member = Member::from(position);
        let (ty, value) = service(parameter?, &member)?;
        members.push(member);
        types.push(ty);
        values.push(value);
    }
    let ReturnType::Type(_, output) = &signature.output else {
        return Err(Error::new_spanned(signature, "a resolver returns a result, such as `FieldResult<...>`"));
    };
    let resolver = format_ident!("__Resolver");
    let text = name.unraw().to_string();
    let item: ItemImpl = parse_quote! {
        impl #resolver_trait for #resolver {
            fn resolver_name() -> &'static str {
                ::core::concat!(::core::module_path!(), "::", #text)
            }
            async fn #method(&self, context: #context) -> #output {
                #name(context, #(#values),*).await
            }
        }
    };
    let implementation = crate::resolver::implement(arguments, &text, &members, item)?;
    // In a block of its own, so that each function can have a struct with the same name.
    Ok(quote! {
        #function
        const _: () = {
            struct #resolver(#(#types),*);
            #implementation
        };
    })
}

/// The mistake of `#[inject]` on a function.
pub(crate) const NO_INJECT: &str =
    "a function needs no #[inject]: each parameter after the first is a service, such as `database: &Database`";

#[cfg(test)]
mod tests {
    use super::*;

    fn expanded(function: ItemFn) -> String {
        expand(quote!(), &function).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn the_function_stays_and_a_struct_calls_it() {
        let function: ItemFn = parse_quote! {
            async fn books(_: FieldContext<query::Books>, all: &Books, names: Arc<dyn Names>) -> Result<i32> { Ok(1) }
        };
        let code = expand(quote!(object = "id"), &function).unwrap().to_string();
        let api = quote!(::cortenql::tenant_api::resolver);
        let block = quote! {
            struct __Resolver(::std::sync::Arc<Books>, Arc<dyn Names>);
            impl #api::FieldResolver<query::Books> for __Resolver {
                fn resolver_name() -> &'static str {
                    ::core::concat!(::core::module_path!(), "::", "books")
                }
                async fn resolve(&self, context: FieldContext<query::Books>) -> Result<i32> {
                    books(context, &*self.0, ::std::sync::Arc::clone(&self.1)).await
                }
                fn requires(&self) -> #api::Requirements<<query::Books as #api::ResolverField>::Arguments> {
                    #api::Requirements::default().and_object("id")
                }
            }
        };
        assert!(code.starts_with(&format!("{} const _ : () = {{ {block}", quote!(#function))), "{code}");
        assert!(code.contains(r#"__Resolver { 0 : services . require ("books") ? , 1 : services"#), "{code}");
    }
    #[test]
    fn the_first_parameter_decides_about_the_trait() {
        for (context, expected) in [
            (quote!(FieldContext<query::Books>), "FieldResolver < query :: Books > for"),
            (quote!(BatchFieldContext<query::Books>), "BatchFieldResolver < query :: Books > for"),
            (quote!(cortenql::prelude::NodeContext<Book>), "NodeResolver < Book > for"),
            (quote!(BatchNodeContext<Book>), "BatchNodeResolver < Book > for"),
        ] {
            let code = expanded(parse_quote!(async fn books(context: #context) -> Result<i32> {}));
            assert!(code.contains(&format!(":: {expected}")), "{code}");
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
                    async fn books(ctx: FieldContext<query::Books>) {}
                ),
                "returns a result",
            ),
            (
                quote!(
                    #[inject(all)]
                    async fn books(ctx: FieldContext<query::Books>) {}
                ),
                "needs no #[inject]",
            ),
        ] {
            let code = expanded(syn::parse2(function).unwrap());
            assert!(code.contains(message), "{code}");
        }
    }
}
