//! The expansion of `schema!`: the generated types of the schema files, and the text of the module's own as `SDL`.
use std::path::{Component, Path, PathBuf};

use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Error, LitStr, Result, Token};

/// One schema file.
struct Source {
    /// Relative to the `Cargo.toml` of the package, with `/` between its parts if it was found in a folder.
    path: String,
    text: String,
    /// Whether the file belongs to the module that calls the macro.
    is_own: bool,
}

/// Generates the code for the listed files, or for the schema folders if none is listed.
pub(crate) fn expand(paths: Punctuated<LitStr, Token![,]>, manifest_dir: &Path) -> Result<Tokens> {
    if paths.is_empty() {
        return expand_folders(manifest_dir);
    }
    let mut sources = Vec::new();
    for path in &paths {
        let file = PathBuf::from(path.value());
        // A drive-relative Windows path (C:query.graphqls) also replaces the base on join.
        if file.has_root() || matches!(file.components().next(), Some(Component::Prefix(_))) {
            let message = format!(
                "`{}` is an absolute path or has a drive prefix: give the path of the schema file relative to the Cargo.toml of this \
                 package, such as \"schema/query.graphqls\"",
                file.display()
            );
            return Err(Error::new_spanned(path, message));
        }
        let text = read(manifest_dir, &path.value()).map_err(|message| Error::new_spanned(path, message))?;
        sources.push(Source { path: path.value(), text, is_own: true });
    }
    generate(&sources)
}

/// Generates the code for the `schema` folder of the package and those of the modules next to it.
fn expand_folders(manifest_dir: &Path) -> Result<Tokens> {
    let failure = |message: String| Error::new(Span::call_site(), message);
    let sources = find_sources(manifest_dir).map_err(failure)?;
    let own: Vec<_> = sources.iter().filter(|source| source.is_own).map(|source| &source.path).collect();
    if own.is_empty() {
        return Err(failure(format!(
            "there are no schema files: put them into the folder `schema` next to the Cargo.toml of this package \
             ({}), with names that end with .graphqls",
            manifest_dir.display()
        )));
    }
    let code = generate(&sources)?;
    Ok(quote! {
        /// The files that `SDL` is made of. The start of the service compares them with the folder.
        #[doc(hidden)]
        pub const SCHEMA_FILES: &[&str] = &[#(#own),*];
        #code
    })
}

/// The schema files of the app that this package is part of, in an order that is the same for all its modules.
///
/// The modules of an app are the packages in its folder `modules`, and the app can have a `schema` folder too. A
/// package that is not in a folder `modules` is an app itself.
fn find_sources(manifest_dir: &Path) -> std::result::Result<Vec<Source>, String> {
    let modules = manifest_dir.parent().filter(|parent| parent.file_name().is_some_and(|name| name == "modules"));
    let (app, to_app) = match modules.and_then(Path::parent) {
        Some(app) => (app, "../../"),
        None => (manifest_dir, ""),
    };
    // Each package with its path from this one.
    let mut packages = vec![(app.to_owned(), to_app.to_owned())];
    if let Ok(entries) = std::fs::read_dir(app.join("modules")) {
        let mut modules: Vec<_> = entries.filter_map(|entry| Some(entry.ok()?.path())).collect();
        modules.sort();
        for module in modules.into_iter().filter(|module| module.join("Cargo.toml").is_file()) {
            let Some(name) = module.file_name().and_then(|name| name.to_str()) else { continue };
            let path = format!("{to_app}modules/{name}/");
            packages.push((module, path));
        }
    }
    let mut sources = Vec::new();
    for (package, path) in packages {
        let is_own = package == manifest_dir;
        let path = if is_own { "" } else { &*path };
        let folder = package.join("schema");
        if !folder.is_dir() {
            continue;
        }
        let files = cortenql_codegen::schema_files(&folder)
            .map_err(|error| format!("cannot read the schema folder `{}`: {error}", folder.display()))?;
        for file in files {
            let path = format!("{path}schema/{file}");
            sources.push(Source { text: read(manifest_dir, &path)?, path, is_own });
        }
    }
    Ok(sources)
}

/// The text of a schema file, or what to say if it cannot be read.
fn read(manifest_dir: &Path, path: &str) -> std::result::Result<String, String> {
    std::fs::read_to_string(manifest_dir.join(path)).map_err(|error| {
        format!(
            "cannot read the schema file `{path}`: {error}. Paths are relative to the Cargo.toml of this package ({})",
            manifest_dir.display()
        )
    })
}

/// The types of all sources, and `SDL` with the own ones.
///
/// The types come from the texts as they were read. Every file is also in an `include_str!`, because that is how
/// stable Rust learns that the crate depends on it: the compiler cannot see what a macro reads.
fn generate(sources: &[Source]) -> Result<Tokens> {
    let include = |source: &Source| {
        let path = &source.path;
        quote! { ::core::include_str!(::core::concat!(::core::env!("CARGO_MANIFEST_DIR"), "/", #path)) }
    };
    let own = sources.iter().filter(|source| source.is_own).map(include);
    let foreign: Vec<_> = sources.iter().filter(|source| !source.is_own).map(include).collect();
    let dependencies = (!foreign.is_empty()).then(|| quote! { const _: &[&str] = &[#(#foreign),*]; });

    let texts: Vec<_> = sources.iter().map(|source| (Path::new(&source.path), source.text.as_str())).collect();
    let is_own = |path: &Path| sources.iter().any(|source| source.is_own && Path::new(&source.path) == path);
    let code = cortenql_codegen::generate_for_module(&texts, is_own)
        .map_err(|error| Error::new(Span::call_site(), format!("the schema is not valid: {error}")))?;
    let items: Tokens = code.parse().map_err(|error| {
        Error::new(Span::call_site(), format!("the code generated for the schema is not valid Rust: {error}"))
    })?;
    Ok(quote! {
        /// The text of the schema files of this module in their order, each followed by a newline.
        pub const SDL: &str = ::core::concat!(#(#own, "\n",)*);
        #dependencies
        #items
    })
}

#[cfg(test)]
mod tests {
    use syn::parse::Parser;

    use super::*;

    /// A directory with schema files for one test.
    struct Package(PathBuf);
    impl Package {
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let directory = std::env::temp_dir().join(format!("cortenql-macros-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&directory).unwrap();
            for (file, text) in files {
                let file = directory.join(file);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, text).unwrap();
            }
            Self(directory)
        }
        fn expand(&self, arguments: &str) -> std::result::Result<String, String> {
            self.expand_in("", arguments)
        }
        /// Calls the macro in the package in this folder.
        fn expand_in(&self, package: &str, arguments: &str) -> std::result::Result<String, String> {
            let paths = Punctuated::<LitStr, Token![,]>::parse_terminated.parse_str(arguments).unwrap();
            expand(paths, &self.0.join(package)).map(|tokens| tokens.to_string()).map_err(|error| error.to_string())
        }
    }
    impl Drop for Package {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn several_files_make_one_schema_in_their_order() {
        let query = "extend type Query { film: Film @resolver }\n# a comment without a line break";
        let package = Package::new("several", &[("query.graphqls", query), ("film.graphqls", "type Film { id: ID }")]);
        for arguments in [r#""query.graphqls", "film.graphqls""#, r#""query.graphqls", "film.graphqls","#] {
            let code = package.expand(arguments).unwrap();
            assert!(code.contains("pub struct Film ="), "{code}");
            assert!(code.contains(":: cortenql :: tenant_api :: graphql_object !"), "{code}");
            let (query, film) = (code.find("\"query.graphqls\"").unwrap(), code.find("\"film.graphqls\"").unwrap());
            assert!(query < film && code.matches("include_str !").count() == 2, "{code}");
            assert!(code.contains("\"/\" , \"query.graphqls\")) , \"\\n\" ,"), "{code}");
        }
    }

    #[test]
    fn without_arguments_the_schema_is_every_file_in_the_folder() {
        let files = [
            ("schema/query.graphqls", "extend type Query { films: [Film] @resolver }"),
            ("schema/films/film.graphqls", "type Film { id: ID }"),
            ("schema/README.md", "not a schema"),
            ("other.graphqls", "type Other { id: ID }"),
        ];
        let code = Package::new("folder", &files).expand("").unwrap();
        assert!(code.contains("pub struct Film =") && !code.contains("Other"), "{code}");
        let find = |file: &str| code.find(&format!("\"schema/{file}\"")).unwrap();
        assert!(find("films/film.graphqls") < find("query.graphqls") && !code.contains("README"), "{code}");
    }

    #[test]
    fn a_module_has_the_types_of_all_modules_and_only_its_own_text() {
        let films = "type Film { planet: Planet cast: BackingData @backingData(class: \"crate::Cast\") }";
        let files = [
            ("app/modules/films/Cargo.toml", ""),
            ("app/modules/films/schema/film.graphqls", films),
            ("app/modules/films/schema/query.graphqls", "extend type Query { films: [Film] @resolver }"),
            ("app/modules/planets/Cargo.toml", ""),
            ("app/modules/planets/schema/planet.graphqls", "type Planet { films: [Film] }"),
            ("app/modules/notes/schema/not-a-package.graphqls", "type Film { id: ID }"),
            ("app/schema/shared.graphqls", "enum Side { LIGHT DARK }"),
        ];
        let package = Package::new("folders", &files);

        let code = package.expand_in("app/modules/films", "").unwrap();
        for name in ["Film", "Planet", "Side"] {
            assert!(code.contains(&format!("{name} = \"{name}\"")), "{name}: {code}");
        }
        assert!(code.contains("crate :: Cast"), "{code}");
        let (sdl, rest) = code.split_once("const _").unwrap();
        let sdl = sdl.split_once("const SDL").unwrap().1;
        assert!(sdl.contains("\"schema/film.graphqls\"") && sdl.contains("\"schema/query.graphqls\""), "{sdl}");
        assert!(!sdl.contains("../"), "{sdl}");
        assert!(rest.contains("\"../../schema/shared.graphqls\""), "{rest}");
        assert!(rest.contains("\"../../modules/planets/schema/planet.graphqls\""), "{rest}");

        // The Rust type of backing data is private to the module that declares it.
        let code = package.expand_in("app/modules/planets", "").unwrap();
        assert!(code.contains("pub struct Film =") && !code.contains("crate :: Cast"), "{code}");
        // The app has the types of its modules too.
        let code = package.expand_in("app", "").unwrap();
        assert!(
            code.contains("pub struct Film =") && code.contains("\"modules/films/schema/film.graphqls\""),
            "{code}"
        );
    }

    #[test]
    fn no_files() {
        for (name, file) in [("none", "README.md"), ("empty", "schema/README.md")] {
            let error = Package::new(name, &[(file, "")]).expand("").unwrap_err();
            assert!(error.starts_with("there are no schema files: put them into the folder `schema`"), "{error}");
        }
    }

    #[test]
    fn paths_must_be_relative_and_files_must_exist() {
        let package = Package::new("paths", &[]);
        let absolute = package.0.join("query.graphqls");
        let error = package.expand(&format!("{:?}", absolute.to_str().unwrap())).unwrap_err();
        assert!(error.contains("is an absolute path") && error.contains("relative to the Cargo.toml"), "{error}");
        let error = package.expand(r#""schema/missing.graphqls""#).unwrap_err();
        assert!(error.starts_with("cannot read the schema file `schema/missing.graphqls`"), "{error}");
        assert!(error.contains(package.0.to_str().unwrap()), "{error}");
        #[cfg(windows)]
        assert!(package.expand(r#""C:query.graphqls""#).unwrap_err().contains("drive prefix"));
    }

    #[test]
    fn a_schema_that_is_not_valid_names_its_file() {
        let files = [("query.graphqls", "extend type Query { a: Int }"), ("broken.graphqls", "type Film {")];
        let package = Package::new("broken", &files);
        let error = package.expand(r#""query.graphqls", "broken.graphqls""#).unwrap_err();
        assert!(error.starts_with("the schema is not valid") && error.contains("broken.graphqls"), "{error}");
        let package = Package::new("unknown", &[("query.graphqls", "extend type Query { a: Missing }")]);
        let error = package.expand(r#""query.graphqls""#).unwrap_err();
        assert!(error.contains("Missing"), "{error}");
    }
}
