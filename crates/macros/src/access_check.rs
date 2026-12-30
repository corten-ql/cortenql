//! The expansion of `#[access_check]` on an async function: the function as it is, and its registration, which is like
//! that of a resolver.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Error, Ident, Item, ItemFn, LitStr, Result, ReturnType, Token, Type};

use crate::function::{check_services, parameter_types, split_generic_type, write_registered, RegisteredFunction};
use crate::types::refuse_generics;

/// What is in the parentheses of `#[access_check]`: nothing, or the fields of the object that the check reads.
struct CheckArguments {
    object: Option<LitStr>,
}
impl Parse for CheckArguments {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.is_empty() {
            return Ok(Self { object: None });
        }
        let name: Ident = input.parse()?;
        if name != "object" {
            let message =
                "#[access_check] has only `object`, as in `object = \"id\"`. If it needs a service, make it a \
                           parameter of the function";
            return Err(Error::new_spanned(name, message));
        }
        input.parse::<Token![=]>()?;
        let object = input.parse()?;
        input.parse::<Option<Token![,]>>()?;
        Ok(Self { object: Some(object) })
    }
}

/// What `#[access_check(arguments)]` writes for `item`. After a mistake, `item` is still there next to the compile error.
pub(crate) fn register_access_check(arguments: Tokens, item: Tokens) -> Tokens {
    let written = match syn::parse2(item.clone()) {
        Ok(Item::Fn(function)) => write_access_check(arguments, &function),
        Ok(_) => Err(Error::new(Span::call_site(), "#[access_check] goes on an async function")),
        Err(error) => Err(error),
    };
    written.unwrap_or_else(|error| {
        let error = error.into_compile_error();
        quote!(#item #error)
    })
}

fn write_access_check(arguments: Tokens, function: &ItemFn) -> Result<Tokens> {
    let check = validate_function(function)?;
    let CheckArguments { object } = syn::parse2(arguments)?;

    let is_for_field = check.register == FIELD_CHECK;
    let object = match object {
        Some(object) if is_for_field => {
            let target = check.target;
            // With the span of the text, so that the error for a mutation is there.
            let is_possible = quote_spanned! {object.span()=>
                const _: () = ::cortenql::module::api::access_check::can_require_fields::<#target>();
            };
            quote!({ #is_possible #object })
        }
        Some(object) => quote!(#object),
        None => quote!(""),
    };
    Ok(write_registered(function, &check, Some(object), &format_ident!("require_for_check")))
}

/// The methods of `Resolvers` that take the function.
const FIELD_CHECK: &str = "__field_check";
const TYPE_CHECK: &str = "__type_check";

/// All that can be wrong with the function itself. No code is written here.
fn validate_function(function: &ItemFn) -> Result<RegisteredFunction<'_>> {
    let signature = &function.sig;
    if signature.asyncness.is_none() {
        return Err(Error::new_spanned(signature.fn_token, "an access check is an `async fn`"));
    }
    refuse_generics(
        &signature.generics,
        "an access check cannot be generic, because it is for one field or type of the schema",
    )?;

    let wrong_first_parameter =
        "the first parameter of an access check is a `FieldCheckContext<...>` or a `TypeCheckContext<...>`";
    let parameters = parameter_types(signature)?;
    let Some((context, service_types)) = parameters.split_first() else {
        return Err(Error::new_spanned(&signature.ident, wrong_first_parameter));
    };
    let Some((register, target)) = what_is_checked(context) else {
        return Err(Error::new_spanned(context, wrong_first_parameter));
    };
    check_services(service_types)?;

    let ReturnType::Type(_, output) = &signature.output else {
        let message = "an access check returns `Result<()>`: `Ok(())` allows access, and an error denies it";
        return Err(Error::new_spanned(signature, message));
    };
    Ok(RegisteredFunction { name: &signature.ident, register, target, service_types: service_types.to_vec(), output })
}

/// The method that takes a function with this first parameter, and the field or the type that it checks.
fn what_is_checked(context: &Type) -> Option<(&'static str, &Type)> {
    let (context, target) = split_generic_type(context)?;
    match context.ident.to_string().as_str() {
        "FieldCheckContext" => Some((FIELD_CHECK, target)),
        "TypeCheckContext" => Some((TYPE_CHECK, target)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn expanded(arguments: Tokens, function: ItemFn) -> String {
        write_access_check(arguments, &function).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn the_first_parameter_decides_what_is_checked() {
        let code = expanded(
            quote!(object = "owner",),
            parse_quote!(
                async fn owner(_: FieldCheckContext<diary::Text>) -> Result<()> {}
            ),
        );
        assert!(code.contains("__module . __field_check :: < diary :: Text , _ , _ >"), "{code}");
        assert!(code.contains("can_require_fields :: < diary :: Text > () ; \"owner\""), "{code}");
        let code = expanded(
            quote!(),
            parse_quote!(
                async fn owner(_: TypeCheckContext<Diary>, all: &Friends) -> Result<()> {}
            ),
        );
        assert!(code.contains("__module . __type_check :: < Diary , _ , _ >"), "{code}");
        assert!(code.contains("__services . require_for_check (\"owner\")"), "{code}");
    }
    #[test]
    fn mistakes() {
        let function: ItemFn = parse_quote!(
            async fn owner(_: TypeCheckContext<Diary>) -> Result<()> {}
        );
        assert!(expanded(quote!(query = "me"), function).contains("has only `object`"));
        let mistakes: [(ItemFn, &str); 6] = [
            (
                parse_quote!(
                    fn owner(_: TypeCheckContext<Diary>) -> Result<()> {}
                ),
                "is an `async fn`",
            ),
            (
                parse_quote!(
                    async fn owner<T>(_: TypeCheckContext<T>) -> Result<()> {}
                ),
                "cannot be generic",
            ),
            (
                parse_quote!(
                    async fn owner() -> Result<()> {}
                ),
                "the first parameter of an access check",
            ),
            (
                parse_quote!(
                    async fn owner(_: FieldContext<diary::Text>) -> Result<()> {}
                ),
                "the first parameter of an access check",
            ),
            (
                parse_quote!(
                    async fn owner(_: TypeCheckContext<Diary>, all: Friends) -> Result<()> {}
                ),
                "a `&T` or",
            ),
            (
                parse_quote!(
                    async fn owner(_: TypeCheckContext<Diary>) {}
                ),
                "returns `Result<()>`",
            ),
        ];
        for (function, message) in mistakes {
            let code = expanded(quote!(), function);
            assert!(code.contains(message), "{code}");
        }
        let code = register_access_check(
            quote!(),
            quote!(
                struct Diary;
            ),
        )
        .to_string();
        assert!(code.starts_with("struct Diary ;") && code.contains("goes on an async function"), "{code}");
    }
}
