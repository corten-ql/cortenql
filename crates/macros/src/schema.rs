//! `schema!`: the generated types of the schema files, and the text of the module's own as `SDL`.
use std::path::{Component, Path, PathBuf};

use cortenql_codegen::{generate_package, generate_with_sdl, source_fingerprint, Source};
use proc_macro2::{Span, TokenStream as Tokens};
use syn::punctuated::Punctuated;
use syn::{Error, LitStr, Result, Token};

/// The Rust code for the listed files, or for the schema folders if none is listed.
pub(crate) fn generate_schema_code(paths: Punctuated<LitStr, Token![,]>, manifest_dir: &Path) -> Result<Tokens> {
    if paths.is_empty() {
        return parse_generated_code(generate_package(manifest_dir));
    }

    let mut sources = Vec::new();
    for path in &paths {
        sources.push(read_schema_file(path, manifest_dir)?);
    }
    parse_generated_code(generate_with_sdl(&sources))
}

/// The file at `path`, which is relative to the `Cargo.toml` of the package.
fn read_schema_file(path: &LitStr, manifest_dir: &Path) -> Result<Source> {
    let file = PathBuf::from(path.value());
    // A drive-relative Windows path (C:query.graphqls) also replaces the base on join.
    let has_drive = matches!(file.components().next(), Some(Component::Prefix(_)));
    if file.has_root() || has_drive {
        let message = format!(
            "`{}` is an absolute path or has a drive prefix: give the path of the schema file relative to the Cargo.toml of this \
             package, such as \"schema/query.graphqls\"",
            file.display()
        );
        return Err(Error::new_spanned(path, message));
    }

    Source::read(manifest_dir, path.value(), true).map_err(|error| Error::new_spanned(path, error))
}

/// The generated code as tokens, or the error of the generator.
fn parse_generated_code(code: std::result::Result<String, String>) -> Result<Tokens> {
    let code = code.map_err(|message| Error::new(Span::call_site(), message))?;
    code.parse().map_err(|error| {
        let message = format!("the code generated for the schema is not valid Rust: {error}");
        Error::new(Span::call_site(), message)
    })
}

/// Whether `cortenql::build` wrote the types in the build script, for the schema files that are there now. If there
/// is no way to compare the files, the types of the build script are taken.
pub(crate) fn build_script_types_are_current() -> bool {
    // `CORTENQL_SCHEMA` alone can also be a variable of the user, so the others that Cargo sets with a build script have
    // to be there too.
    for name in ["CORTENQL_SCHEMA", "CORTENQL_SCHEMA_SOURCES", "OUT_DIR"] {
        if std::env::var_os(name).is_none() {
            return false;
        }
    }
    let Some(manifest_dir) = std::env::var_os("CARGO_MANIFEST_DIR") else { return true };
    let Ok(fingerprint_of_build) = std::env::var("CORTENQL_SCHEMA_SOURCES") else { return true };
    let Ok(fingerprint_now) = source_fingerprint(Path::new(&manifest_dir)) else { return true };
    fingerprint_now == fingerprint_of_build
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
            generate_schema_code(paths, &self.0.join(package))
                .map(|tokens| tokens.to_string())
                .map_err(|error| error.to_string())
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
            assert!(code.contains(":: cortenql :: module :: api :: graphql_object !"), "{code}");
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
            ("app/Cargo.toml", ""),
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
