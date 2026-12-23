//! The macros of CortenQL that run in the compiler: [`schema!`], [`#[resolver]`](macro@resolver),
//! [`#[inject]`](macro@inject), [`#[provide]`](macro@provide) and [`#[fragment]`](macro@fragment).
//!
//! Use them from the `cortenql` crate: the code they generate refers to `::cortenql::tenant_api` and
//! `::cortenql::tenant_runtime`. The `cortenql` package provides this library name by default. If you rename
//! the dependency to `graph`, add `extern crate graph as cortenql;` at your crate root.
mod fragment;
mod function;
mod provide;
mod resolver;
mod schema;

use proc_macro::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{parse_macro_input, Error, LitStr, Token};

/// Generates the Rust types of a schema, and its text as the constant `SDL`, in the module where it is called.
/// `cortenql::module!()` calls it for you.
///
/// Without arguments, the schema is in the folder `schema` next to the `Cargo.toml` of the package that calls the
/// macro: all files that end with `.graphqls` or `.graphql`, also in the folders below, sorted by path. If
/// the package is in a folder `modules`, the other packages there are modules of the same app. Then there are Rust
/// types for the schemas of all of them and for the `schema` folder of the app, if it has one, so modules can refer
/// to each other's types without depending on each other. `SDL` has only the package's own files. Fields with
/// `@backingData` of other modules are left out, since their Rust types are private to those modules.
///
/// With arguments, the schema is made of the listed files alone, in this order. They are string literals, and a
/// comma at the end is allowed. Paths are relative to the `Cargo.toml` of the package, and they may lead out of it
/// with `..`; absolute paths are refused.
///
/// The files must be UTF-8, and they do not contain CortenQL's own definitions. The code exists only in the
/// compiler: nothing is written to the sources. Cargo builds the crate again when one of the files changes or is
/// removed. It does not see a file that is new in a folder until a source file of the crate changes too; in a
/// debug build, `compose` fails and says so. `SDL` is the text of the files in their order, each followed by a newline,
/// and it is what a `Tenant` gives to the service.
///
/// It is a compile error if a file cannot be read or the schema is not valid; the message names the file. Call
/// the macro once in a module, since each call defines `SDL`.
///
/// ```ignore
/// mod schema {
///     cortenql::schema!();
/// }
///
/// mod listed {
///     cortenql::schema!("schemas/query.graphqls", "schemas/film.graphqls");
/// }
/// ```
#[proc_macro]
pub fn schema(input: TokenStream) -> TokenStream {
    let paths = parse_macro_input!(input with Punctuated::<LitStr, Token![,]>::parse_terminated);
    let expanded = match std::env::var_os("CARGO_MANIFEST_DIR") {
        Some(manifest_dir) => schema::expand(paths, std::path::Path::new(&manifest_dir)),
        None => Err(Error::new(proc_macro2::Span::call_site(), "schema! needs Cargo: CARGO_MANIFEST_DIR is not set")),
    };
    expanded.unwrap_or_else(Error::into_compile_error).into()
}

/// The types for `cortenql::module!`: the file that `cortenql::build` wrote in the build script, or the same as
/// `schema!()` if there is none.
#[doc(hidden)]
#[proc_macro]
pub fn __module_types(input: TokenStream) -> TokenStream {
    if std::env::var_os("CORTENQL_SCHEMA").is_none() {
        return schema(input);
    }
    quote!(::core::include!(::core::concat!(::core::env!("OUT_DIR"), "/schema.rs"));).into()
}

/// Makes a function a resolver, which `cortenql::module!` and `tenant_module!` find. Goes on an `async fn`.
///
/// The first parameter says what the function resolves:
///
/// | First parameter                  | Resolves                                            | Returns                         |
/// |----------------------------------|-----------------------------------------------------|---------------------------------|
/// | `FieldContext<query::Book>`      | a field with `@resolver`                            | `FieldResult<query::Book>`      |
/// | `BatchFieldContext<query::Book>` | a field with `@resolver(isBatching: true)`          | `BatchFieldResult<query::Book>` |
/// | `NodeContext<Book>`              | a node of a type with `@resolver`                   | `NodeResult<Book>`              |
/// | `BatchNodeContext<Book>`         | nodes of a type with `@resolver(isBatching: true)`  | `BatchNodeResult<Book>`         |
///
/// The attribute reads these names, so do not rename them in an import. The results are other names for a `Result`, so
/// `Result<String>` is also right for a field of type `String!`.
///
/// Each further parameter is a service, such as a database: a `&T`, or an `Arc<T>` if the function has to keep it. `T`
/// can be a trait, as in `&dyn Clock`. It gets the service of its type: one that was given to the module, or else one
/// that the module makes with [`#[provide]`](macro@provide). The services are looked up once, when the module is put
/// together, and the service does not start if one is missing.
///
/// A field resolver can require selections, which the engine resolves before it runs the resolver:
///
/// - `object = "..."`: fields of the object that has the field. Read them with `ctx.object_value()`.
/// - `query = "..."`: fields of the query type. Read them with `ctx.query_value()`.
/// - `variables(name = argument("path"))`: variables of the two, such as `$name`. The value is an argument of the
///   field, or with `object_field` or `query_field` a field that is required. Paths have dots between the names.
/// - `provider = function`: an async function that computes variables from the arguments of the field. Their source is
///   `computed`, with their type, as in `variables(first = computed("Int!"))`. `VariablesProvider` has an example.
///   The field fails if the function does not return exactly these names. The type is only declared: nothing compares
///   the value with it.
///
/// `object` and `query` take a string literal with a list of fields or a document of fragments, as `Requirements`
/// describes. The build of the service checks it against the schema, and the compiler does not.
///
/// The function is not changed, so Rust code can call it as well. The attribute writes a struct with the services, whose
/// `impl` of the trait calls the function, and adds an entry to a list that the linker collects, with the path of the
/// Rust module, so that `tenant_module!` can take the resolvers of its module.
///
/// ```ignore
/// #[resolver]
/// async fn greeting(_: FieldContext<query::Greeting>) -> FieldResult<query::Greeting> {
///     Ok(Some("Hello, World!".into()))
/// }
///
/// // Needs two other fields of the user:
/// #[resolver(object = "firstname lastname")]
/// async fn full_name(ctx: FieldContext<user::FullName>) -> FieldResult<user::FullName> {
///     let user = ctx.object_value().await?;
///     Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
/// }
///
/// // Needs a service:
/// #[resolver]
/// async fn create_user(ctx: FieldContext<mutation::CreateUser>, database: &Database) -> FieldResult<mutation::CreateUser> {
///     let input = ctx.arguments().input()?;
///     let id = database.add(&input.firstname()?, &input.lastname()?);
///     ctx.node_ref(&GlobalID::new(id))
/// }
/// ```
///
/// # On an `impl`
///
/// The attribute also goes on the `impl` of one of the four traits. The resolver is then a unit struct, or its fields
/// are services and [`#[inject]`](macro@inject) names them. This is for requirements that are built at runtime, or
/// whose text is not a string literal but a constant, `concat!` or `include_str!`: write the method `requires` of the
/// trait yourself, without the properties above.
///
/// A generic function or `impl` is a compile error. Register a generic resolver with the methods of `TenantModule`
/// instead.
#[proc_macro_attribute]
pub fn resolver(arguments: TokenStream, item: TokenStream) -> TokenStream {
    resolver::expand(arguments.into(), item.into()).into()
}

/// Names the fields of a resolver that are services, such as a database. Goes on the `impl` together with
/// [`#[resolver]`](macro@resolver), above or below it. A resolver that is a function has its services as parameters and
/// does not need this.
///
/// The names must be all fields of the struct. Each gets the service of its type: one that was given to the
/// module, or else one that the module makes with [`#[provide]`](macro@provide). The service does not start if one
/// is missing.
///
/// The two attributes find each other by their names, so do not rename them in an import.
///
/// ```ignore
/// struct CreateUser {
///     database: Arc<Database>,
/// }
/// #[resolver]
/// #[inject(database)]
/// impl FieldResolver<mutation::CreateUser> for CreateUser {
///     async fn resolve(&self, ctx: FieldContext<mutation::CreateUser>) -> Result<User> {
///         let input = ctx.arguments().input()?;
///         let id = self.database.add(&input.firstname()?, &input.lastname()?);
///         ctx.node_ref(&GlobalID::new(id))
///     }
/// }
///
/// // In lib.rs. The app calls `users::module().with_service(database)`.
/// cortenql::module!();
/// ```
#[proc_macro_attribute]
pub fn inject(fields: TokenStream, item: TokenStream) -> TokenStream {
    resolver::expand_inject(fields.into(), item.into()).into()
}

/// Makes the fragments in a constant known to the module, so that its resolvers can spread them by name in what
/// they require and in the queries they run. Goes on a `const` of type `&str` that has one or more definitions
/// like `fragment Name on Type { field }`, in any file of the module.
///
/// The constant itself is not changed, so Rust code can use it as well. The attribute adds an entry to a list that
/// the linker collects, with the path of the Rust module, in the same way as [`#[resolver]`](macro@resolver).
/// `cortenql::module!` and `tenant_module!` take the entries of their module, so a fragment is only known to the
/// module it is written in.
///
/// A syntax mistake in a string literal is a compile error. A field that the type does not have, and two
/// fragments with one name in a module, are found when the service starts.
///
/// ```ignore
/// #[fragment]
/// const CHARACTER_IDENTITY_FIELDS: &str = "fragment CharacterIdentityFields on Character { name birthYear }";
///
/// #[resolver(object = "fragment _ on Character { ...CharacterIdentityFields }")]
/// async fn display_name(ctx: FieldContext<character::DisplayName>) -> FieldResult<character::DisplayName> {
///     ctx.object_value().await?.name_or_throw()
/// }
/// ```
#[proc_macro_attribute]
pub fn fragment(arguments: TokenStream, item: TokenStream) -> TokenStream {
    fragment::expand(arguments.into(), item.into()).into()
}

/// Makes a service for the [resolvers](macro@resolver) of the module that have a parameter of its type, so that nobody
/// has to hand it to the module. Goes on a struct or on a function, in any file of the module.
///
/// - On a struct, the service is made with `Default`.
/// - On a function, the service is what the function returns: `T` or `Arc<T>`, also in a `Result`. Its parameters
///   are services too, each an `Arc`, so one service can be made of others.
///
/// A resolver finds the service by its type `T`, as it finds one that was given with `with_service`. A module
/// can provide each type once. The service is made when the first resolver needs it, and all resolvers of the
/// module share it. What the app gives with `with_service` is used in place of a provided service of the same type,
/// so a test can replace one.
///
/// The item itself is not changed. The attribute adds an entry to a list that the linker collects, with the
/// path of the Rust module, in the same way as [`#[resolver]`](macro@resolver).
///
/// The service does not start if a resolver needs a type that is neither given nor provided, if the module
/// provides a type twice, or if provided services need each other in a circle. A function cannot be `async`,
/// because modules are put together before anything runs: what needs to wait, such as a database connection, is
/// made by the app and given with `with_service`.
///
/// ```ignore
/// #[provide]
/// #[derive(Default)]
/// pub struct Characters(Mutex<BTreeMap<u32, Character>>);
///
/// #[provide]
/// fn films() -> FilmsById {
///     BTreeMap::from([("1", Film { title: "A New Hope" })])
/// }
///
/// #[provide]
/// fn cast(characters: Arc<Characters>, films: Arc<FilmsById>) -> Cast {
///     Cast::of(&characters, &films)
/// }
///
/// #[resolver]
/// async fn all_characters(ctx: FieldContext<query::AllCharacters>, characters: &Characters) -> FieldResult<query::AllCharacters> { ... }
/// ```
#[proc_macro_attribute]
pub fn provide(arguments: TokenStream, item: TokenStream) -> TokenStream {
    provide::expand(arguments.into(), item.into()).into()
}
