//! What is in the parentheses of `#[resolver]`, and the method `requires` that it stands for. `function` writes the
//! rest of the expansion.
use proc_macro2::TokenStream as Tokens;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::token::Paren;
use syn::{parenthesized, Error, Ident, LitStr, Path, Result, Token, Type};

/// The properties of `#[resolver]`, with an example of each.
const PROPERTIES: [(&str, &str); 4] = [
    ("object", r#"object = "...""#),
    ("query", r#"query = "...""#),
    ("variables", r#"variables(name = argument("path"))"#),
    ("provider", "provider = function"),
];

/// Whether a kind of resolver can require fields.
#[derive(Clone, Copy)]
pub(crate) enum Requires {
    Fields,
    /// It cannot, and this is what the error message calls what it is for.
    Nothing(&'static str),
}

/// What is in the parentheses of `#[resolver]`.
#[derive(Default)]
pub(crate) struct ResolverArguments {
    /// The names of the properties that are there, such as `object`.
    properties: Vec<Ident>,
    /// The selections on the object that has the field.
    object: Option<LitStr>,
    /// The selections on the query type.
    query: Option<LitStr>,
    /// The variables of the selections: each name, and the code that makes a `Variable` of it.
    variables: Vec<(Ident, Tokens)>,
    /// The variables that `provider` computes: each name, the word `computed`, and the type.
    computed: Vec<(Ident, Ident, LitStr)>,
    /// The function that computes them.
    provider: Option<Path>,
}
impl Parse for ResolverArguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut arguments = Self::default();
        while !input.is_empty() {
            let name = input.parse()?;
            if input.peek(Token![=]) || input.peek(Paren) {
                arguments.parse_property(name, input)?;
            } else if let Some((_, example)) = PROPERTIES.iter().find(|(property, _)| name == property) {
                let message = format!("`{name}` needs a value, as in `{example}`");
                return Err(Error::new_spanned(name, message));
            } else {
                let message = format!("`{name}` has no value. If it is a service, make it a parameter of the function");
                return Err(Error::new_spanned(name, message));
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        let is_missing = |text: &Option<LitStr>| text.as_ref().is_none_or(|text| text.value().trim().is_empty());
        let has_selections = !(is_missing(&arguments.object) && is_missing(&arguments.query));
        let property = arguments.properties.iter().find(|name| *name == "variables" || *name == "provider");
        if let Some(property) = property.filter(|_| !has_selections) {
            let message = "the variables are for the selections in `object` and `query`, and there are none";
            return Err(Error::new_spanned(property, message));
        }
        match (arguments.computed.first(), &arguments.provider) {
            (Some((_, computed, _)), None) => {
                let message = "a computed variable needs `provider` with the function that computes it";
                Err(Error::new_spanned(computed, message))
            }
            (None, Some(provider)) => {
                let message = "the function computes the variables that are `computed`, and there are none";
                Err(Error::new_spanned(provider, message))
            }
            _ => Ok(arguments),
        }
    }
}
impl ResolverArguments {
    /// Reads what comes after the name of a property.
    fn parse_property(&mut self, name: Ident, input: ParseStream) -> Result<()> {
        if self.properties.contains(&name) {
            return Err(Error::new_spanned(&name, format!("#[resolver] already has `{name}`")));
        }
        let text = |input: ParseStream| input.parse::<Token![=]>().and_then(|_| input.parse().map(Some));
        match name.to_string().as_str() {
            "object" => self.object = text(input)?,
            "query" => self.query = text(input)?,
            "variables" => {
                let content;
                parenthesized!(content in input);
                while !content.is_empty() {
                    self.parse_variable(&content)?;
                    if !content.is_empty() {
                        content.parse::<Token![,]>()?;
                    }
                }
            }
            "provider" => {
                input.parse::<Token![=]>()?;
                let message = "`provider` takes the name of an async function, as in `provider = function`";
                self.provider = Some(input.parse().map_err(|error: Error| Error::new(error.span(), message))?);
            }
            _ => {
                let known = "`object`, `query`, `variables` and `provider`";
                let message = format!("unknown property `{name}`: #[resolver] has {known}");
                return Err(Error::new_spanned(name, message));
            }
        }
        self.properties.push(name);
        Ok(())
    }
    /// Reads a variable, such as `short = argument("short")`.
    fn parse_variable(&mut self, input: ParseStream) -> Result<()> {
        // It can have the name of a Rust keyword, such as `$type`.
        let name = input.call(Ident::parse_any)?.unraw();
        let (variables, computed) = (self.variables.iter().map(|it| &it.0), self.computed.iter().map(|it| &it.0));
        if variables.chain(computed).any(|other| *other == name) {
            return Err(Error::new_spanned(&name, format!("there is already a variable `{name}`")));
        }
        input.parse::<Token![=]>()?;
        let no_source = |error: Error| Error::new(error.span(), "expected a source, such as `argument(\"path\")`");
        let source: Ident = input.parse().map_err(no_source)?;
        let constructor = match source.to_string().as_str() {
            "argument" => quote!(from_argument),
            "object_field" => quote!(from_object_field),
            "query_field" => quote!(from_query_field),
            "computed" => quote!(),
            _ => {
                let known = "`argument`, `object_field`, `query_field` and `computed`";
                let message = format!("unknown source `{source}`: there are {known}");
                return Err(Error::new_spanned(source, message));
            }
        };
        let content;
        parenthesized!(content in input);
        let path: LitStr = content.parse()?;
        content.parse::<Option<Token![,]>>()?;
        if source == "computed" {
            if path.value().trim().is_empty() || path.value().contains(':') {
                return Err(Error::new_spanned(path, "expected a GraphQL type, as in `computed(\"Int!\")`"));
            }
            self.computed.push((name, source, path));
            return Ok(());
        }
        let text = name.to_string();
        self.variables.push((name, quote!(::cortenql::module::api::resolver::Variable::#constructor(#text, #path))));
        Ok(())
    }

    /// The method `requires` of a resolver for `target`: the marker of a field, or the type of a node. Empty if there are
    /// no properties.
    pub(crate) fn requires(&self, target: &Type, requires: Requires) -> Result<Tokens> {
        let Some(property) = self.properties.first() else { return Ok(quote!()) };
        if let Requires::Nothing(kind) = requires {
            let message = format!("the resolver of {kind} cannot require fields, so it has no `{property}`");
            return Err(Error::new_spanned(property, message));
        }
        let (object, query) = (self.object.iter(), self.query.iter());
        let variables = self.variables.iter().map(|(_, variable)| variable);
        let types = self.computed.iter().map(|(name, _, ty)| format!("{name}: {}", ty.value()));
        let types = quote!(&[#(#types),*]);
        let api = quote!(::cortenql::module::api::resolver);
        // With the span of the function, also for the path of `new`, the compiler reports a wrong signature there.
        let provider = self.provider.iter().map(|function| {
            quote_spanned!(function.span()=>
                ::cortenql::module::api::resolver::VariablesProvider::new(#types, #function))
        });
        // With the span of the property, so that the error for a mutation is there.
        let is_possible = quote_spanned! {property.span()=>
            const _: () = ::cortenql::module::api::resolver::can_require_fields::<#target>();
        };
        Ok(quote! {
            fn requires(&self) -> #api::Requirements<<#target as #api::ResolverField>::Arguments> {
                #is_possible
                #api::Requirements::default()
                    #(.and_object(#object))*
                    #(.and_query(#query))*
                    #(.with_variable(#variables))*
                    #(.with_variables_provider(#provider))*
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requires(arguments: Tokens, requires: Requires) -> String {
        let requires = syn::parse2::<ResolverArguments>(arguments)
            .and_then(|arguments| arguments.requires(&syn::parse_quote!(character::Profile), requires));
        requires.map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn properties_become_the_requirements() {
        let arguments = quote! {
            object = "id name",
            query = "films { title }",
            variables(type = argument("film.type"), id = object_field("id",), last = query_field("last"),
                max = computed("Int!"),),
            provider = Self::variables,
        };
        let api = quote!(::cortenql::module::api::resolver);
        let expected = quote! {
            fn requires(&self) -> #api::Requirements<<character::Profile as #api::ResolverField>::Arguments> {
                const _: () = #api::can_require_fields::<character::Profile>();
                #api::Requirements::default().and_object("id name").and_query("films { title }")
                    .with_variable(#api::Variable::from_argument("type", "film.type"))
                    .with_variable(#api::Variable::from_object_field("id", "id"))
                    .with_variable(#api::Variable::from_query_field("last", "last"))
                    .with_variables_provider(#api::VariablesProvider::new(&["max: Int!"], Self::variables))
            }
        };
        assert_eq!(expected.to_string(), requires(arguments, Requires::Fields));
        assert_eq!("", requires(quote!(), Requires::Nothing("a node")));
    }
    #[test]
    fn mistakes_with_properties() {
        for (arguments, message) in [
            (quote!(objct = "id"), "unknown property `objct`"),
            (quote!(object = "id", object = "name"), "already has `object`"),
            (quote!(object = "id", books), "`books` has no value"),
            (quote!(query), "`query` needs a value"),
            (quote!(object = ), "expected string literal"),
            (quote!(variables(id = argument("id"))), "the variables are for the selections"),
            (quote!(object = " ", variables(id = argument("id"))), "the variables are for the selections"),
            (quote!(object = "id", variables(id = "id")), "expected a source, such as `argument("),
            (quote!(object = "id", variables(id = arg("id"))), "unknown source `arg`"),
            (quote!(query = "b", variables(a = argument("a"), a = argument("b"))), "already a variable `a`"),
            (quote!(query = "b", variables(a = computed("Int"))), "needs `provider`"),
            (quote!(query = "b", variables(a = computed("a: Int"))), "expected a GraphQL type"),
            (quote!(query = "b", provider = "variables"), "takes the name of an async function"),
            (quote!(query = "b", provider = variables), "that are `computed`, and there are none"),
        ] {
            let error = requires(arguments, Requires::Fields);
            assert!(error.contains(message), "{error}");
        }
        for kind in ["a node", "a subscription"] {
            let error = requires(quote!(query = "books"), Requires::Nothing(kind));
            assert!(error.contains(&format!("{kind} cannot require fields")), "{error}");
        }
    }
}
