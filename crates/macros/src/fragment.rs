//! The expansion of `#[fragment]`: the constant as it is, followed by an entry in the list of fragments.
use std::collections::HashSet;

use apollo_compiler::ast::Definition;
use apollo_compiler::parser::Parser;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::{Error, Expr, ItemConst, Lit, Result};

/// The expansion of `#[fragment]` on `item`. After a mistake, `item` is still there next to the compile error, so
/// that code which uses the constant does not fail as well.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let entry = entry(arguments, item.clone()).unwrap_or_else(Error::into_compile_error);
    quote!(#item #entry)
}

/// The entry for the constant `item`, which has a document of fragments.
///
/// The syntax of the document is checked here if the value is a string literal. Other values, such as `concat!`,
/// are only known to the compiler after the macro, so they are checked when the service starts.
fn entry(arguments: Tokens, item: Tokens) -> Result<Tokens> {
    if !arguments.is_empty() {
        return Err(Error::new_spanned(arguments, "#[fragment] takes no arguments"));
    }
    let usage = "#[fragment] needs a constant, as in `const NAME: &str = \"fragment Name on Type { field }\";`";
    let item: ItemConst = syn::parse2(item).map_err(|_| Error::new(Span::call_site(), usage))?;
    if let Expr::Lit(literal) = &*item.expr {
        let Lit::Str(document) = &literal.lit else { return Err(Error::new_spanned(literal, usage)) };
        let parsed = Parser::new().parse_ast(document.value(), "fragment.graphql");
        let parsed = parsed.map_err(|error| Error::new_spanned(document, error.errors.to_string()))?;
        let only_fragments = parsed.definitions.iter().all(|it| matches!(it, Definition::FragmentDefinition(_)));
        if parsed.definitions.is_empty() || !only_fragments {
            let message = "#[fragment] needs one or more definitions like `fragment Name on Type { field }`";
            return Err(Error::new_spanned(document, message));
        }
        let mut names = HashSet::new();
        let mut fragments = parsed.definitions.iter().filter_map(Definition::as_fragment_definition);
        if let Some(twice) = fragments.find(|fragment| !names.insert(&fragment.name)) {
            return Err(Error::new_spanned(document, format!("there is already a fragment `{}`", twice.name)));
        }
    }
    let name = &item.ident;
    if name == "_" {
        return Err(Error::new_spanned(name, usage));
    }
    // A deprecated constant is reported where somebody uses it, and not here.
    Ok(quote! {
        #[allow(deprecated)]
        const _: () = { ::cortenql::module::runtime::registration::inventory::submit! {
            ::cortenql::module::runtime::registration::Fragments::new(
                ::cortenql::module::runtime::__cortenql_registration_path!(),
                #name,
            )
        } };
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expansion of the attribute on a constant with this value, and the constant itself.
    fn expanded(value: &str) -> (String, String) {
        let item: Tokens = format!("const TITLE: &str = {value};").parse().unwrap();
        (expand(Tokens::new(), item.clone()).to_string(), item.to_string())
    }

    #[test]
    fn the_constant_stays_and_gets_an_entry() {
        let (code, item) = expanded(r#""fragment Title on Film { title }""#);
        assert!(code.starts_with(&item), "{code}");
        assert!(code.contains("registration :: Fragments :: new"), "{code}");
        assert!(code.ends_with("! () , TITLE ,) } } ;"), "{code}");
        // Several fragments, and a value that is not a literal.
        let values = [r#""fragment A on Film { title } fragment B on Film { id }""#, r#"concat!("fragment A", "!")"#];
        for value in values {
            let (code, _) = expanded(value);
            assert!(!code.contains("compile_error"), "{code}");
        }
    }

    #[test]
    fn mistakes_keep_the_constant() {
        for (value, message) in [
            (r#""fragment Title on Film { title""#, "expected R_CURLY"),
            (r#""{ title }""#, "#[fragment] needs one or more definitions"),
            (r#""fragment A on Film { title } fragment A on Film { id }""#, "already a fragment `A`"),
            ("1", "#[fragment] needs a constant"),
        ] {
            let (code, item) = expanded(value);
            assert!(code.starts_with(&item), "{code}");
            assert!(code.contains("compile_error") && code.contains(message), "{code}");
        }
        let function = expand(
            Tokens::new(),
            quote!(
                fn title() {}
            ),
        )
        .to_string();
        assert!(function.contains("#[fragment] needs a constant"), "{function}");
        let arguments = expand(
            quote!(films),
            quote!(
                const TITLE: &str = "";
            ),
        )
        .to_string();
        assert!(arguments.contains("#[fragment] takes no arguments"), "{arguments}");
    }
}
