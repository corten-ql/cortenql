//! The expansion of `#[access_check]` on an async function: the function as it is, and its registration, which is like
//! that of a resolver.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use syn::{Error, Item, ItemFn, Result, ReturnType};

use crate::function::{check_services, parameter_types, split_generic_type, write_registered, RegisteredFunction};
use crate::types::refuse_generics;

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
    if !arguments.is_empty() {
        let message = "#[access_check] has no arguments. If it needs a service, make it a parameter of the function";
        return Err(Error::new_spanned(arguments, message));
    }
    let check = validate_function(function)?;
    Ok(write_registered(function, &check, None, &format_ident!("require_for_check")))
}

/// All that can be wrong with the function itself. No code is written here.
fn validate_function(function: &ItemFn) -> Result<RegisteredFunction<'_>> {
    let signature = &function.sig;
    if signature.asyncness.is_none() {
        return Err(Error::new_spanned(signature.fn_token, "an access check is an `async fn`"));
    }
    refuse_generics(
        &signature.generics,
        "an access check cannot be generic, because it is for one field of the schema",
    )?;

    let wrong_first_parameter = "the first parameter of an access check is a `FieldCheckContext<...>`";
    let parameters = parameter_types(signature)?;
    let Some((context, service_types)) = parameters.split_first() else {
        return Err(Error::new_spanned(&signature.ident, wrong_first_parameter));
    };
    let target = match split_generic_type(context) {
        Some((context, target)) if context.ident == "FieldCheckContext" => target,
        _ => return Err(Error::new_spanned(context, wrong_first_parameter)),
    };
    check_services(service_types)?;

    let ReturnType::Type(_, output) = &signature.output else {
        let message = "an access check returns `Result<()>`: `Ok(())` allows access, and an error denies it";
        return Err(Error::new_spanned(signature, message));
    };
    Ok(RegisteredFunction {
        name: &signature.ident,
        register: "__field_check",
        target,
        service_types: service_types.to_vec(),
        output,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn expanded(arguments: Tokens, function: ItemFn) -> String {
        write_access_check(arguments, &function).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn the_function_is_registered_with_its_services() {
        let function = parse_quote!(
            async fn owner(_: FieldCheckContext<diary::Text>, all: &Friends) -> Result<()> {}
        );
        let code = expanded(quote!(), function);
        assert!(code.contains("__module . __field_check :: < diary :: Text , _ , _ >"), "{code}");
        assert!(code.contains("__services . require_for_check (\"owner\")"), "{code}");
    }
    #[test]
    fn mistakes() {
        let function: ItemFn = parse_quote!(
            async fn owner(_: FieldCheckContext<diary::Text>) -> Result<()> {}
        );
        assert!(expanded(quote!(object = "owner"), function).contains("has no arguments"));
        let mistakes: [(ItemFn, &str); 6] = [
            (
                parse_quote!(
                    fn owner(_: FieldCheckContext<diary::Text>) -> Result<()> {}
                ),
                "is an `async fn`",
            ),
            (
                parse_quote!(
                    async fn owner<T>(_: FieldCheckContext<T>) -> Result<()> {}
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
                    async fn owner(_: FieldCheckContext<diary::Text>, all: Friends) -> Result<()> {}
                ),
                "a `&T` or",
            ),
            (
                parse_quote!(
                    async fn owner(_: FieldCheckContext<diary::Text>) {}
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
