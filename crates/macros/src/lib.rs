//! The macros of CortenQL that run in the compiler: [`schema!`], [`#[resolver]`](macro@resolver),
//! [`#[access_check]`](macro@access_check), [`#[provide]`](macro@provide) and [`#[fragment]`](macro@fragment).
//!
//! Use them from the `cortenql` crate: the code they generate refers to `::cortenql::module::api` and
//! `::cortenql::module::runtime`. The `cortenql` package provides this library name by default. If you rename
//! the dependency to `graph`, add `extern crate graph as cortenql;` at your crate root.
mod access_check;
mod fragment;
mod function;
mod provide;
mod resolver;
mod schema;
mod types;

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
/// and it is what a `Module` gives to the service.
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
    let Some(manifest_dir) = std::env::var_os("CARGO_MANIFEST_DIR") else {
        let message = "schema! needs Cargo: CARGO_MANIFEST_DIR is not set";
        return Error::new(proc_macro2::Span::call_site(), message).into_compile_error().into();
    };
    let generated_code = schema::generate_schema_code(paths, std::path::Path::new(&manifest_dir));
    generated_code.unwrap_or_else(Error::into_compile_error).into()
}

/// The types for `cortenql::module!`: the file that `cortenql::build` wrote in the build script, or the same as
/// `schema!()` if there is none, or if it was written before a new `schema` folder was there.
#[doc(hidden)]
#[proc_macro]
pub fn __module_types(input: TokenStream) -> TokenStream {
    if !schema::build_script_types_are_current() {
        return schema(input);
    }
    quote!(::core::include!(::core::concat!(::core::env!("OUT_DIR"), "/schema.rs"));).into()
}

/// Makes a function a resolver, which `cortenql::module!` and `resolvers!` find. Goes on an `async fn`.
///
/// The first parameter says what the function resolves:
///
/// | First parameter                  | Resolves                                            | Returns                         |
/// |----------------------------------|-----------------------------------------------------|---------------------------------|
/// | `FieldContext<query::Book>`      | a field with `@resolver`                            | `FieldResult<query::Book>`      |
/// | `BatchFieldContext<query::Book>` | a field with `@resolver(isBatching: true)`          | `BatchFieldResult<query::Book>` |
/// | `NodeContext<Book>`              | a node of a type with `@resolver`                   | `NodeResult<Book>`              |
/// | `BatchNodeContext<Book>`         | nodes of a type with `@resolver(isBatching: true)`  | `BatchNodeResult<Book>`         |
/// | `SubscriptionContext<subscription::Sold>` | a field of the subscription type           | `SubscriptionResult<subscription::Sold>` |
///
/// The attribute reads these names, so do not rename them in an import. The results are other names for a `Result`, so
/// `Result<String>` is also right for a field of type `String!`.
///
/// Each further parameter is a service, such as a database: a `&T`, or an `Arc<T>` if the function has to keep it. `T`
/// can be a trait, as in `&dyn Clock`. It gets the service of its type: one that the app gives with
/// `compose(...)?.provide(...)`, or else one that the module makes with [`#[provide]`](macro@provide). The services are
/// looked up once, when the service is built, and it does not start if one is missing.
///
/// The resolver of a field, except for a mutation or a subscription, can require selections, which the engine resolves
/// before it runs the resolver:
///
/// - `object = "..."`: fields of the object that has the field. Read them with `ctx.object_value()`.
/// - `query = "..."`: fields of the query type. Read them with `ctx.query_value()`.
/// - `variables(name = argument("path"))`: variables of the two, such as `$name`. The value is an argument of the
///   field, or with `object_field` or `query_field` a field that is required. Paths have dots between the names.
/// - `provider = function`: an async function that computes variables from the arguments of the field. Their source is
///   `computed`, with their type, as in `variables(first = computed("Int!"))`. `VariablesProvider` has an example.
///   The field fails if the function does not return exactly these names, or a value that does not have its type.
///
/// `object` and `query` take a string literal with a list of fields or a document of fragments, as `Requirements`
/// describes. The build of the service checks it against the schema, and the compiler does not.
///
/// The function is not changed, so Rust code can call it as well. The attribute adds an entry to a list
/// that the linker collects, with the path of the Rust module, so that `resolvers!` can take the resolvers of its module.
/// The entry looks up the services and keeps a closure that calls the function with them.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../module/testdata/examples.rs"));
/// #[resolver]
/// async fn greet(ctx: FieldContext<query::Greet>) -> FieldResult<query::Greet> {
///     Ok(Some(format!("Hello, {}!", ctx.arguments().name()?)))
/// }
///
/// // Needs two other fields of the user:
/// #[resolver(object = "firstname lastname")]
/// async fn full_name(ctx: FieldContext<user::FullName>) -> FieldResult<user::FullName> {
///     let user = ctx.object_value().await?;
///     Ok(format!("{} {}", user.try_firstname()?, user.try_lastname()?))
/// }
///
/// // Needs a service:
/// #[resolver]
/// async fn create_user(ctx: FieldContext<mutation::CreateUser>, database: &Database) -> FieldResult<mutation::CreateUser> {
///     let input = ctx.arguments().input()?;
///     let id = database.add(&input.firstname()?, &input.lastname()?);
///     ctx.node_ref(&GlobalId::new(id))
/// }
/// # fn main() {}
/// ```
///
/// A function with a type parameter, such as `count<F>`, is a compile error, because a resolver is for one field or type
/// of the schema. To share code between resolvers, call another function from each of them.
#[proc_macro_attribute]
pub fn resolver(arguments: TokenStream, item: TokenStream) -> TokenStream {
    function::register_resolver(arguments.into(), item.into()).into()
}

/// Makes a function an access check, which `cortenql::module!` and `resolvers!` find. Goes on an `async fn` that returns
/// `Result<()>`: `Ok(())` allows access, and an error denies it. The client gets the error in place of the value.
///
/// The first parameter says what the check is for:
///
/// | First parameter                    | Checks                                                                |
/// |------------------------------------|-----------------------------------------------------------------------|
/// | `FieldCheckContext<user::Lastname>` | one field, also a mutation. `ctx.arguments()` has its arguments       |
/// | `TypeCheckContext<User>`           | every object of the type, wherever it is                              |
///
/// The attribute reads these names, so do not rename them in an import. Each further parameter is a service, as in a
/// [resolver](macro@resolver).
///
/// With `object = "..."`, the check requires fields of the object. The engine resolves them first, and their own checks
/// do not apply. Read them with `ctx.object_value()`. If one of them failed, both of its getters fail in a check, so with
/// `?` access is denied. The check of a mutation or a subscription cannot require fields, because it would run them.
///
/// A module can only check what is in its own schema files. For anything else, and for rules of the whole app, the app
/// has `AccessChecks`. If a field or a type has several checks, all of them must allow access.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../module/testdata/examples.rs"));
/// struct Viewer {
///     id: String,
/// }
///
/// #[access_check(object = "id")]
/// async fn only_oneself(ctx: TypeCheckContext<User>) -> Result<()> {
///     let id = ctx.object_value()?.try_id()?;
///     match ctx.request_context::<Viewer>() {
///         Some(viewer) if viewer.id == id.internal_id() => Ok(()),
///         _ => Err(Error::message("Only for the user")),
///     }
/// }
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn access_check(arguments: TokenStream, item: TokenStream) -> TokenStream {
    access_check::register_access_check(arguments.into(), item.into()).into()
}

/// Makes the fragments in a constant known to the module, so that its resolvers can spread them by name in what
/// they require and in the queries they run. Goes on a `const` of type `&str` that has one or more definitions
/// like `fragment Name on Type { field }`, in any file of the module.
///
/// The constant itself is not changed, so Rust code can use it as well. The attribute adds an entry to a list that
/// the linker collects, with the path of the Rust module, in the same way as [`#[resolver]`](macro@resolver).
/// `cortenql::module!` and `resolvers!` take the entries of their module, so a fragment is only known to the
/// module it is written in.
///
/// A syntax mistake in a string literal is a compile error, and so are two fragments with one name in it. A field that
/// the type does not have, and two fragments with one name in different constants of a module, are found when the
/// service starts, also if no resolver uses the fragment. So is a mistake in another value, such as `concat!`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../module/testdata/examples.rs"));
/// #[fragment]
/// const USER_NAMES: &str = "fragment UserNames on User { firstname lastname }";
///
/// #[resolver(object = "fragment _ on User { ...UserNames }")]
/// async fn full_name(ctx: FieldContext<user::FullName>) -> FieldResult<user::FullName> {
///     let user = ctx.object_value().await?;
///     Ok(format!("{} {}", user.try_firstname()?, user.try_lastname()?))
/// }
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn fragment(arguments: TokenStream, item: TokenStream) -> TokenStream {
    fragment::register_fragments(arguments.into(), item.into()).into()
}

/// Makes a service for the [resolvers](macro@resolver) of the module that have a parameter of its type, so that nobody
/// has to hand it to the module. Goes on a struct or on a function, in any file of the module.
///
/// - On a struct, the service is made with `Default`.
/// - On a function, the service is what the function returns: `T` or `Arc<T>`, also in a `Result`. Its parameters
///   are services too, each an `Arc`, so one service can be made of others. Write `Arc` and `Result` with these names:
///   the attribute does not know what another name for them stands for, and takes it for the service itself.
///
/// A resolver finds the service by its type `T`, as it finds one that the app gives with `compose(...)?.provide(...)`. A module
/// can provide each type once. The service is made when the first resolver needs it, and all resolvers of the
/// module share it. What the app gives is used in place of a provided service of the same type,
/// so a test can replace one.
///
/// The item itself is not changed. The attribute adds an entry to a list that the linker collects, with the
/// path of the Rust module, in the same way as [`#[resolver]`](macro@resolver).
///
/// The service does not start if a resolver needs a type that is neither given nor provided, if the module
/// provides a type twice, or if services that a resolver needs need each other in a circle. A function cannot be
/// `async`, because modules are put together before anything runs: what needs to wait, such as a database connection,
/// is made by the app and given with `provide`.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../module/testdata/examples.rs"));
/// # use std::sync::atomic::{AtomicU32, Ordering};
/// # struct Greeter {
/// #     visits: Arc<Visits>,
/// #     names: Arc<Vec<String>>,
/// # }
/// # impl Greeter {
/// #     fn greet(&self, name: &str) -> Result<String> {
/// #         let count = self.visits.0.fetch_add(1, Ordering::Relaxed);
/// #         Ok(format!("{name} is visitor {count}, known: {}", self.names.iter().any(|known| known == name)))
/// #     }
/// # }
/// #[provide]
/// #[derive(Default)]
/// struct Visits(AtomicU32);
///
/// #[provide]
/// fn names() -> Vec<String> {
///     vec!["Luke".into(), "Leia".into()]
/// }
///
/// // Made of the two services above:
/// #[provide]
/// fn greeter(visits: Arc<Visits>, names: Arc<Vec<String>>) -> Greeter {
///     Greeter { visits, names }
/// }
///
/// #[resolver]
/// async fn greet(ctx: FieldContext<query::Greet>, greeter: &Greeter) -> FieldResult<query::Greet> {
///     greeter.greet(&ctx.arguments().name()?).map(Some)
/// }
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn provide(arguments: TokenStream, item: TokenStream) -> TokenStream {
    provide::register_service(arguments.into(), item.into()).into()
}
