//! The expansion of `#[resolver]` on an `impl`: the `impl` with its requirements, followed by an entry in the list of
//! registrations. `function` makes such an `impl` for a function. `#[inject]` generates nothing itself. It moves to a place where `#[resolver]` finds it.
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Paren;
use syn::{
    parenthesized, parse_quote, Attribute, Error, GenericArgument, Ident, ImplItem, Item, ItemImpl, LitStr, Member,
    Path, PathArguments, Result, Token, Type,
};

/// The properties of `#[resolver]`, with an example of each.
const PROPERTIES: [(&str, &str); 4] = [
    ("object", r#"object = "...""#),
    ("query", r#"query = "...""#),
    ("variables", r#"variables(name = argument("path"))"#),
    ("provider", "provider = function"),
];

/// What is in the parentheses of `#[resolver]`.
#[derive(Default)]
struct ResolverArguments {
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
                let message = format!("`{name}` needs a value, as in `{example}`. A service belongs into #[inject]");
                return Err(Error::new_spanned(name, message));
            } else {
                let message = format!(
                    "`{name}` has no value. If it is a service, move it to #[inject({name})]. A function takes it as a parameter"
                );
                return Err(Error::new_spanned(name, message));
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        if arguments.object.is_none() && arguments.query.is_none() && !arguments.properties.is_empty() {
            let message = "the variables are for the selections in `object` and `query`, and there are none";
            return Err(Error::new_spanned(&arguments.properties[0], message));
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
        self.variables.push((name, quote!(::cortenql::tenant_api::resolver::Variable::#constructor(#text, #path))));
        Ok(())
    }
}

/// The expansion of `#[resolver(arguments)]` on `item`.
///
/// After a mistake, `item` is still there next to the compile error. Without it, an editor would know nothing of
/// the `impl` while somebody types the arguments, and complete nothing in it.
pub(crate) fn expand(arguments: Tokens, item: Tokens) -> Tokens {
    let mut item = match syn::parse2(item.clone()) {
        Ok(Item::Impl(item)) => item,
        Ok(Item::Fn(function)) => {
            return crate::function::expand(arguments, &function).unwrap_or_else(|error| with_error(item, error));
        }
        Ok(_) => {
            let message = "#[resolver] goes on an async function, or on an impl of a resolver trait";
            return with_error(item, Error::new(Span::call_site(), message));
        }
        Err(error) => return with_error(item, error),
    };
    // Compilers expand the attributes of an item from the top, so an `#[inject]` below is still there.
    let (inject, others) = item.attrs.drain(..).partition(|attribute| is_named(attribute, "inject"));
    item.attrs = others;
    let written = quote!(#item);
    expand_impl(arguments, inject, item).unwrap_or_else(|error| with_error(written, error))
}

/// The expansion of `#[inject(fields)]` on `item`, if it is above `#[resolver]`: the attribute moves below it.
pub(crate) fn expand_inject(fields: Tokens, item: Tokens) -> Tokens {
    let mut resolver = match syn::parse2(item.clone()) {
        Ok(Item::Impl(resolver)) => resolver,
        Ok(Item::Fn(_)) => return with_error(item, Error::new(Span::call_site(), crate::function::NO_INJECT)),
        Ok(_) => return with_error(item, Error::new(Span::call_site(), "#[inject] goes on the impl of a resolver")),
        Err(error) => return with_error(item, error),
    };
    let Some(position) = resolver.attrs.iter().position(|attribute| is_named(attribute, "resolver")) else {
        let message = "#[inject] goes together with #[resolver], under that name, on the impl of a resolver";
        return with_error(item, Error::new(Span::call_site(), message));
    };
    resolver.attrs.insert(position + 1, parse_quote!(#[::cortenql::inject(#fields)]));
    quote!(#resolver)
}

fn with_error(item: Tokens, error: Error) -> Tokens {
    let error = error.into_compile_error();
    quote!(#item #error)
}

/// Whether the attribute has this name, also with a path in front, such as `cortenql::inject`.
fn is_named(attribute: &Attribute, name: &str) -> bool {
    attribute.path().segments.last().is_some_and(|segment| segment.ident == name)
}

/// `item` with its requirements, and its registration, for the services in `inject`.
fn expand_impl(arguments: Tokens, inject: Vec<Attribute>, item: ItemImpl) -> Result<Tokens> {
    let mut services = vec![];
    let mut import = quote!();
    if let Some(second) = inject.get(1) {
        return Err(Error::new_spanned(second, "a resolver has one #[inject], with all its fields"));
    }
    if let Some(inject) = inject.first() {
        services = inject.parse_args_with(Punctuated::<_, Token![,]>::parse_terminated)?.into_iter().collect();
        if services.is_empty() {
            return Err(Error::new_spanned(inject, "#[inject] needs the names of fields, as in #[inject(database)]"));
        }
        // The compiler does not see the attribute anymore, and would call an import of it unused.
        let path = inject.path();
        import = quote_spanned!(path.span()=> const _: () = { #[allow(unused_imports)] use #path as _; };);
    }
    let resolver = &item.self_ty;
    let implementation = implement(arguments, &quote!(#resolver).to_string(), &services, item)?;
    Ok(quote!(#implementation #import))
}

/// `item` with its requirements, and its registration. See [`registration`] for `name` and `services`.
pub(crate) fn implement(arguments: Tokens, name: &str, services: &[Member], mut item: ItemImpl) -> Result<Tokens> {
    let arguments: ResolverArguments = syn::parse2(arguments)?;
    let requires = requires(&arguments, &item)?;
    let registration = registration(name, services, &item)?;
    item.items.extend(requires);
    Ok(quote!(#item #registration))
}

/// The method `requires` with what the properties say, or `None` if there are none.
fn requires(arguments: &ResolverArguments, item: &ItemImpl) -> Result<Option<ImplItem>> {
    let ResolverTrait { target, is_node, .. } = resolver_trait(item)?;
    let Some(property) = arguments.properties.first() else { return Ok(None) };
    if is_node {
        let message = format!("the resolver of a node cannot require fields, so it has no `{property}`");
        return Err(Error::new_spanned(property, message));
    }
    let written = item.items.iter().find_map(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == "requires" => Some(&method.sig.ident),
        _ => None,
    });
    if let Some(written) = written {
        let message = format!("#[resolver] has `{property}`, so it writes `requires` itself. Remove one of them");
        return Err(Error::new_spanned(written, message));
    }
    let (object, query) = (arguments.object.iter(), arguments.query.iter());
    let variables = arguments.variables.iter().map(|(_, variable)| variable);
    let types = arguments.computed.iter().map(|(name, _, ty)| format!("{name}: {}", ty.value()));
    let types = quote!(&[#(#types),*]);
    let api = quote!(::cortenql::tenant_api::resolver);
    // With the span of the function, also for the path of `new`, the compiler reports a wrong signature there.
    let provider = arguments.provider.iter().map(|function| {
        quote_spanned!(function.span()=>
            ::cortenql::tenant_api::resolver::VariablesProvider::new(#types, #function))
    });
    Ok(Some(ImplItem::Verbatim(quote! {
        fn requires(&self) -> #api::Requirements<<#target as #api::ResolverField>::Arguments> {
            #api::Requirements::default() #(.and_object(#object))* #(.and_query(#query))* #(.with_variable(#variables))*
                #(.with_variables_provider(#provider))*
        }
    })))
}

/// What the trait of a resolver says about it.
struct ResolverTrait<'a> {
    /// The method of `TenantModule` that takes the resolver.
    register: Tokens,
    /// The type argument: the marker of a field, or the type of a node.
    target: &'a Type,
    /// Whether it resolves nodes, which require nothing.
    is_node: bool,
}

/// The trait of `item`. Fails with a compile error for an `impl` that `#[resolver]` cannot register.
fn resolver_trait(item: &ItemImpl) -> Result<ResolverTrait<'_>> {
    let usage = "#[resolver] needs an impl of FieldResolver, BatchFieldResolver, NodeResolver or BatchNodeResolver";
    let Some(resolver_trait) = item.trait_.as_ref().and_then(|(_, path, _)| path.segments.last()) else {
        return Err(Error::new_spanned(&item.self_ty, usage));
    };
    let (register, is_node) = match resolver_trait.ident.to_string().as_str() {
        "FieldResolver" => (quote!(with_field), false),
        "BatchFieldResolver" => (quote!(with_batch_field), false),
        "NodeResolver" => (quote!(with_node), true),
        "BatchNodeResolver" => (quote!(with_batch_node), true),
        _ => return Err(Error::new_spanned(resolver_trait, usage)),
    };
    let target = match &resolver_trait.arguments {
        PathArguments::AngleBracketed(arguments) => match arguments.args.first() {
            Some(GenericArgument::Type(target)) if arguments.args.len() == 1 => target,
            _ => return Err(Error::new_spanned(resolver_trait, usage)),
        },
        _ => return Err(Error::new_spanned(resolver_trait, usage)),
    };
    if !item.generics.params.is_empty() {
        let message = "a generic resolver cannot be registered by #[resolver], use TenantModule instead";
        return Err(Error::new_spanned(&item.generics, message));
    }
    Ok(ResolverTrait { register, target, is_node })
}

/// The code that registers the resolver of `item`: an `inventory` entry that adds it to a module with
/// `with_field`, `with_batch_field`, `with_node` or `with_batch_node`, depending on the trait.
///
/// `services` are the fields of the resolver to fill, and `name` is what an error calls the resolver if one of them is
/// missing. Fails with a compile error for other `impl`s.
fn registration(name: &str, services: &[Member], item: &ItemImpl) -> Result<Tokens> {
    let ResolverTrait { register, target, .. } = resolver_trait(item)?;
    let resolver = &item.self_ty;
    let (parameter, value) = if services.is_empty() {
        // Also right for a unit struct. If there are fields, the compiler says which ones are missing.
        (quote!(_), quote!(#resolver {}))
    } else {
        (quote!(services), quote!(#resolver { #(#services: services.require(#name)?),* }))
    };
    Ok(quote! {
        ::cortenql::tenant_runtime::registration::inventory::submit! {
            ::cortenql::tenant_runtime::registration::Registration::new(
                ::cortenql::tenant_runtime::__cortenql_registration_path!(),
                |module, #parameter| Ok(module.#register::<#target, _>(#value)),
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered(services: &[Member], item: ItemImpl) -> String {
        registration("Books", services, &item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }
    #[test]
    fn each_trait_has_its_kind_of_registration() {
        let names = ["FieldResolver", "BatchFieldResolver", "NodeResolver", "BatchNodeResolver"];
        for (name, method) in names.iter().zip(["with_field", "with_batch_field", "with_node", "with_batch_node"]) {
            let name = Ident::new(name, Span::call_site());
            let code = registered(&[], parse_quote!(impl api::#name<query::Books> for Books {}));
            assert!(code.contains(&format!("module . {method} :: < query :: Books , _ > (Books {{ }})")), "{code}");
        }
    }
    #[test]
    fn other_impls_are_refused() {
        let error = |item| registered(&[], item);
        assert!(error(parse_quote!(impl Books {})).starts_with("#[resolver] needs an impl of"));
        assert!(error(parse_quote!(impl Clone for Books {})).starts_with("#[resolver] needs an impl of"));
        assert!(error(parse_quote!(impl FieldResolver for Books {})).starts_with("#[resolver] needs an impl of"));
        let generic = error(parse_quote!(
            impl<T> FieldResolver<T> for Books {}
        ));
        assert!(generic.starts_with("a generic resolver"), "{generic}");
    }
    #[test]
    fn the_impl_stays_after_a_mistake() {
        let item = quote!(impl FieldResolver<query::Books> for Books { fn body() {} });
        for arguments in [quote!(first second), quote!(= "text")] {
            let code = expand(arguments, item.clone()).to_string();
            assert!(code.starts_with(&item.to_string()) && code.contains("compile_error"), "{code}");
        }
        let code = expand(
            quote!(),
            quote!(
                struct Books;
            ),
        )
        .to_string();
        assert!(code.starts_with("struct Books ;") && code.contains("goes on an async function"), "{code}");
    }
    #[test]
    fn inject_fills_the_fields_on_either_side_of_resolver() {
        let resolver = quote!(impl NodeResolver<Book> for BookNode {});
        let services = "BookNode { books : services . require (\"BookNode\") ? }";
        for inject in [quote!(#[inject(books)]), quote!(#[cortenql::inject(books,)])] {
            let code = expand(quote!(), quote!(#inject #resolver)).to_string();
            assert!(code.starts_with(&resolver.to_string()) && code.contains(services), "{code}");
        }
        // Above, it moves below and leaves the rest to `#[resolver]`.
        let moved = expand_inject(quote!(books), quote!(#[cortenql::resolver] #[allow(unused)] #resolver));
        let expected = quote!(#[cortenql::resolver] #[::cortenql::inject(books)] #[allow(unused)] #resolver);
        assert_eq!(expected.to_string(), moved.to_string());
    }
    #[test]
    fn mistakes_with_inject() {
        let resolver = quote!(impl NodeResolver<Book> for BookNode {});
        let alone = expand_inject(quote!(books), resolver.clone());
        let expand = |arguments, inject| expand(arguments, quote!(#inject #resolver));
        for (code, message) in [
            (alone, "#[inject] goes together with #[resolver]"),
            (expand(quote!(books), quote!()), "If it is a service, move it to #[inject(books)]"),
            (expand(quote!(), quote!(#[inject(books)] #[inject(authors)])), "a resolver has one #[inject]"),
            (expand(quote!(), quote!(#[inject()])), "needs the names of fields"),
        ] {
            let code = code.to_string();
            assert!(code.starts_with(&resolver.to_string()) && code.contains(message), "{code}");
        }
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
        let item = quote!(
            #[inject(cast)]
            impl BatchFieldResolver<character::Profile> for Profile {
                fn body() {}
            }
        );
        let code = expand(arguments, item);
        let api = quote!(::cortenql::tenant_api::resolver);
        let expected = quote! {
            impl BatchFieldResolver<character::Profile> for Profile {
                fn body() {}
                fn requires(&self) -> #api::Requirements<<character::Profile as #api::ResolverField>::Arguments> {
                    #api::Requirements::default().and_object("id name").and_query("films { title }")
                        .with_variable(#api::Variable::from_argument("type", "film.type"))
                        .with_variable(#api::Variable::from_object_field("id", "id"))
                        .with_variable(#api::Variable::from_query_field("last", "last"))
                        .with_variables_provider(#api::VariablesProvider::new(&["max: Int!"], Self::variables))
                }
            }
        };
        assert!(code.to_string().starts_with(&expected.to_string()), "{code}");
    }
    #[test]
    fn mistakes_with_properties() {
        let field = quote!(impl FieldResolver<query::Books> for Books { fn requires() {} });
        let node = quote!(impl BatchNodeResolver<Book> for BookNode {});
        for (arguments, item, message) in [
            (quote!(objct = "id"), &field, "unknown property `objct`"),
            (quote!(object = "id", object = "name"), &field, "already has `object`"),
            (quote!(object = "id", books), &field, "`books` has no value"),
            (quote!(query), &field, "`query` needs a value"),
            (quote!(object = ), &field, "expected string literal"),
            (quote!(variables(id = argument("id"))), &field, "the variables are for the selections"),
            (quote!(object = "id", variables(id = "id")), &field, "expected a source, such as `argument("),
            (quote!(object = "id", variables(id = arg("id"))), &field, "unknown source `arg`"),
            (quote!(query = "b", variables(a = argument("a"), a = argument("b"))), &field, "already a variable `a`"),
            (quote!(query = "b", variables(a = computed("Int"))), &field, "needs `provider`"),
            (quote!(query = "b", variables(a = computed("a: Int"))), &field, "expected a GraphQL type"),
            (quote!(query = "b", provider = "variables"), &field, "takes the name of an async function"),
            (quote!(query = "b", provider = variables), &field, "that are `computed`, and there are none"),
            (quote!(query = "books"), &field, "Remove one of them"),
            (quote!(query = "books"), &node, "a node cannot require fields"),
        ] {
            let code = expand(arguments, item.clone()).to_string();
            assert!(code.starts_with(&item.to_string()) && code.contains(message), "{code}");
        }
    }
}
