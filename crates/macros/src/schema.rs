//! The expansion of `schema!`: the generated types of the schema files, and their text as `SDL`.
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
}

/// Generates the code for the listed files, or for the schema folder if none is listed.
pub(crate) fn expand(paths: Punctuated<LitStr, Token![,]>, manifest_dir: &Path) -> Result<Tokens> {
    if paths.is_empty() {
        let sources = find_sources(manifest_dir).map_err(|message| Error::new(Span::call_site(), message))?;
        let files = sources.iter().map(|source| &source.path);
        let code = generate(&sources)?;
        return Ok(quote! {
            /// The files that `SDL` is made of. The start of the service compares them with the folder.
            #[doc(hidden)]
            pub const SCHEMA_FILES: &[&str] = &[#(#files),*];
            #code
        });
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
        sources.push(Source { path: path.value(), text });
    }
    generate(&sources)
}

/// The files in the folder `schema` of the package. Fails if there are none.
fn find_sources(manifest_dir: &Path) -> std::result::Result<Vec<Source>, String> {
    let folder = manifest_dir.join("schema");
    let files = if folder.is_dir() { cortenql_codegen::schema_files(&folder) } else { Ok(vec![]) };
    let files = files.map_err(|error| format!("cannot read the schema folder `{}`: {error}", folder.display()))?;
    if files.is_empty() {
        return Err(format!(
            "there are no schema files: put them into the folder `schema` next to the Cargo.toml of this package \
             ({}), with names that end with .graphqls",
            manifest_dir.display()
        ));
    }
    let source = |file| {
        let path = format!("schema/{file}");
        Ok(Source { text: read(manifest_dir, &path)?, path })
    };
    files.into_iter().map(source).collect()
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

/// The types of the sources, and their text as `SDL`.
///
/// The types come from the texts as they were read. `SDL` is made of `include_str!` of the same files, because
/// that is how stable Rust learns that the crate depends on them: the compiler cannot see what a macro reads.
fn generate(sources: &[Source]) -> Result<Tokens> {
    let includes = sources.iter().map(|source| {
        let path = &source.path;
        quote! { ::core::include_str!(::core::concat!(::core::env!("CARGO_MANIFEST_DIR"), "/", #path)) }
    });
    let texts: Vec<_> = sources.iter().map(|source| (Path::new(&source.path), source.text.as_str())).collect();
    let code = cortenql_codegen::generate_from_sources(&texts)
        .map_err(|error| Error::new(Span::call_site(), format!("the schema is not valid: {error}")))?;
    let items: Tokens = code.parse().map_err(|error| {
        Error::new(Span::call_site(), format!("the code generated for the schema is not valid Rust: {error}"))
    })?;
    Ok(quote! {
        /// The text of the schema files in their order, each followed by a newline.
        pub const SDL: &str = ::core::concat!(#(#includes, "\n",)*);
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
            let paths = Punctuated::<LitStr, Token![,]>::parse_terminated.parse_str(arguments).unwrap();
            expand(paths, &self.0).map(|tokens| tokens.to_string()).map_err(|error| error.to_string())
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
