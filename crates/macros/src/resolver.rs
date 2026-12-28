//! What is in the parentheses of `#[resolver]`, and the requirements that it stands for. `function` writes the rest.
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
    /// The variables of the selections that are read from a path.
    variables: Vec<PathVariable>,
    /// The variables that `provider` computes.
    computed: Vec<ComputedVariable>,
    /// The function that computes them.
    provider: Option<Path>,
}

/// A variable such as `short = argument("short")`.
struct PathVariable {
    name: Ident,
    /// The code that makes a `Variable` of it.
    code: Tokens,
}

/// A variable such as `first = computed("Int!")`.
struct ComputedVariable {
    name: Ident,
    /// The word `computed`, where an error about it is reported.
    source: Ident,
    graphql_type: LitStr,
}

impl Parse for ResolverArguments {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut arguments = Self::default();
        while !input.is_empty() {
            arguments.parse_property(input)?;
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        arguments.check_variables_have_selections()?;
        arguments.check_computed_variables_have_provider()?;
        Ok(arguments)
    }
}
impl ResolverArguments {
    /// Reads a property, such as `object = "id"`.
    fn parse_property(&mut self, input: ParseStream) -> Result<()> {
        let name: Ident = input.parse()?;
        let has_value = input.peek(Token![=]) || input.peek(Paren);
        if !has_value {
            return Err(property_without_value(&name));
        }
        if self.properties.contains(&name) {
            return Err(Error::new_spanned(&name, format!("#[resolver] already has `{name}`")));
        }

        match name.to_string().as_str() {
            "object" => self.object = Some(parse_selections(input)?),
            "query" => self.query = Some(parse_selections(input)?),
            "variables" => self.parse_variables(input)?,
            "provider" => self.provider = Some(parse_provider(input)?),
            _ => {
                let known = "`object`, `query`, `variables` and `provider`";
                let message = format!("unknown property `{name}`: #[resolver] has {known}");
                return Err(Error::new_spanned(name, message));
            }
        }
        self.properties.push(name);
        Ok(())
    }

    /// Reads what comes after `variables`: a list in parentheses.
    fn parse_variables(&mut self, input: ParseStream) -> Result<()> {
        let content;
        parenthesized!(content in input);
        while !content.is_empty() {
            self.parse_variable(&content)?;
            if !content.is_empty() {
                content.parse::<Token![,]>()?;
            }
        }
        Ok(())
    }

    /// Reads a variable, such as `short = argument("short")`.
    fn parse_variable(&mut self, input: ParseStream) -> Result<()> {
        // It can have the name of a Rust keyword, such as `$type`.
        let name = input.call(Ident::parse_any)?.unraw();
        if self.has_variable(&name) {
            return Err(Error::new_spanned(&name, format!("there is already a variable `{name}`")));
        }
        input.parse::<Token![=]>()?;
        let no_source = |error: Error| Error::new(error.span(), "expected a source, such as `argument(\"path\")`");
        let source: Ident = input.parse().map_err(no_source)?;

        let constructor = match source.to_string().as_str() {
            "argument" => quote!(from_argument),
            "object_field" => quote!(from_object_field),
            "query_field" => quote!(from_query_field),
            "computed" => {
                let graphql_type = parse_graphql_type(input)?;
                self.computed.push(ComputedVariable { name, source, graphql_type });
                return Ok(());
            }
            _ => {
                let known = "`argument`, `object_field`, `query_field` and `computed`";
                let message = format!("unknown source `{source}`: there are {known}");
                return Err(Error::new_spanned(source, message));
            }
        };
        let path = parse_text_in_parentheses(input)?;
        let text = name.to_string();
        let code = quote!(::cortenql::module::api::resolver::Variable::#constructor(#text, #path));
        self.variables.push(PathVariable { name, code });
        Ok(())
    }

    fn has_variable(&self, name: &Ident) -> bool {
        self.variables.iter().any(|variable| variable.name == *name)
            || self.computed.iter().any(|variable| variable.name == *name)
    }

    fn check_variables_have_selections(&self) -> Result<()> {
        if has_text(&self.object) || has_text(&self.query) {
            return Ok(());
        }
        for property in &self.properties {
            if property == "variables" || property == "provider" {
                let message = "the variables are for the selections in `object` and `query`, and there are none";
                return Err(Error::new_spanned(property, message));
            }
        }
        Ok(())
    }

    fn check_computed_variables_have_provider(&self) -> Result<()> {
        match (self.computed.first(), &self.provider) {
            (Some(variable), None) => {
                let message = "a computed variable needs `provider` with the function that computes it";
                Err(Error::new_spanned(&variable.source, message))
            }
            (None, Some(provider)) => {
                let message = "the function computes the variables that are `computed`, and there are none";
                Err(Error::new_spanned(provider, message))
            }
            _ => Ok(()),
        }
    }

    /// Fails if there are properties, but this kind of resolver cannot require fields.
    pub(crate) fn check_allowed(&self, requires: Requires) -> Result<()> {
        let Requires::Nothing(kind) = requires else { return Ok(()) };
        let Some(property) = self.properties.first() else { return Ok(()) };
        let message = format!("the resolver of {kind} cannot require fields, so it has no `{property}`");
        Err(Error::new_spanned(property, message))
    }

    /// The `Requirements` of a resolver for `target`: the marker of a field, or the type of a node. `None` if this kind of
    /// resolver cannot have any.
    pub(crate) fn write_requirements(&self, target: &Type, requires: Requires) -> Option<Tokens> {
        if matches!(requires, Requires::Nothing(_)) {
            return None;
        }
        let api = quote!(::cortenql::module::api::resolver);
        let Some(property) = self.properties.first() else {
            return Some(quote!(#api::Requirements::default()));
        };

        let mut calls = vec![];
        if let Some(object) = &self.object {
            calls.push(quote!(.and_object(#object)));
        }
        if let Some(query) = &self.query {
            calls.push(quote!(.and_query(#query)));
        }
        for PathVariable { code, .. } in &self.variables {
            calls.push(quote!(.with_variable(#code)));
        }
        if let Some(function) = &self.provider {
            let provider = self.write_provider(function);
            calls.push(quote!(.with_variables_provider(#provider)));
        }
        // With the span of the property, so that the error for a mutation is there.
        let is_possible = quote_spanned! {property.span()=>
            const _: () = ::cortenql::module::api::resolver::can_require_fields::<#target>();
        };
        Some(quote! {{
            #is_possible
            #api::Requirements::default() #(#calls)*
        }})
    }

    /// The code that makes a `VariablesProvider` of the function, with the variables that it has to return.
    fn write_provider(&self, function: &Path) -> Tokens {
        let mut variables = vec![];
        for ComputedVariable { name, graphql_type, .. } in &self.computed {
            variables.push(format!("{name}: {}", graphql_type.value()));
        }
        let variables = quote!(&[#(#variables),*]);
        // With the span of the function, also for the path of `new`, the compiler reports a wrong signature there.
        quote_spanned!(function.span()=>
            ::cortenql::module::api::resolver::VariablesProvider::new(#variables, #function))
    }
}

/// The error for a name that has neither `=` nor parentheses behind it.
fn property_without_value(name: &Ident) -> Error {
    for (property, example) in PROPERTIES {
        if name == property {
            return Error::new_spanned(name, format!("`{name}` needs a value, as in `{example}`"));
        }
    }
    let message = format!("`{name}` has no value. If it is a service, make it a parameter of the function");
    Error::new_spanned(name, message)
}

/// Reads what comes after `object` or `query`, such as `= "id"`.
fn parse_selections(input: ParseStream) -> Result<LitStr> {
    input.parse::<Token![=]>()?;
    input.parse()
}

/// Reads what comes after `provider`, such as `= function`.
fn parse_provider(input: ParseStream) -> Result<Path> {
    input.parse::<Token![=]>()?;
    let message = "`provider` takes the name of an async function, as in `provider = function`";
    input.parse().map_err(|error: Error| Error::new(error.span(), message))
}

/// Reads what comes after `computed`, such as `("Int!")`.
fn parse_graphql_type(input: ParseStream) -> Result<LitStr> {
    let graphql_type = parse_text_in_parentheses(input)?;
    let text = graphql_type.value();
    if text.trim().is_empty() || text.contains(':') {
        return Err(Error::new_spanned(graphql_type, "expected a GraphQL type, as in `computed(\"Int!\")`"));
    }
    Ok(graphql_type)
}

/// Reads `("text")`. A comma after the text is allowed.
fn parse_text_in_parentheses(input: ParseStream) -> Result<LitStr> {
    let content;
    parenthesized!(content in input);
    let text = content.parse()?;
    content.parse::<Option<Token![,]>>()?;
    Ok(text)
}

fn has_text(selections: &Option<LitStr>) -> bool {
    selections.as_ref().is_some_and(|selections| !selections.value().trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requirements(arguments: Tokens, requires: Requires) -> String {
        let requirements = syn::parse2::<ResolverArguments>(arguments).and_then(|arguments| {
            arguments.check_allowed(requires)?;
            Ok(arguments.write_requirements(&syn::parse_quote!(character::Profile), requires))
        });
        requirements.map_or_else(|error| error.to_string(), |tokens| quote!(#tokens).to_string())
    }
    #[test]
    fn properties_become_the_requirements() {
        let arguments = quote! {
            object = "id name",
            query = "films { title }",
            variables(type = argument("film.type"), id = object_field("id",), last = query_field("last"),
                max = computed("Int!"),),
            provider = variables,
        };
        let api = quote!(::cortenql::module::api::resolver);
        let expected = quote! {{
            const _: () = #api::can_require_fields::<character::Profile>();
            #api::Requirements::default().and_object("id name").and_query("films { title }")
                .with_variable(#api::Variable::from_argument("type", "film.type"))
                .with_variable(#api::Variable::from_object_field("id", "id"))
                .with_variable(#api::Variable::from_query_field("last", "last"))
                .with_variables_provider(#api::VariablesProvider::new(&["max: Int!"], variables))
        }};
        assert_eq!(expected.to_string(), requirements(arguments, Requires::Fields));
        assert_eq!(quote!(#api::Requirements::default()).to_string(), requirements(quote!(), Requires::Fields));
        assert_eq!("", requirements(quote!(), Requires::Nothing("a node")));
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
            let error = requirements(arguments, Requires::Fields);
            assert!(error.contains(message), "{error}");
        }
        for kind in ["a node", "a subscription"] {
            let error = requirements(quote!(query = "books"), Requires::Nothing(kind));
            assert!(error.contains(&format!("{kind} cannot require fields")), "{error}");
        }
    }
}
