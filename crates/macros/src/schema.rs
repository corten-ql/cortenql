//! The expansion of `schema!`: the generated types of the listed files, and their text as `SDL`.
use std::path::{Component, Path, PathBuf};

use proc_macro2::{Span, TokenStream as Tokens};
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Error, LitStr, Result, Token};

/// Reads the files, relative to `manifest_dir`, and generates the code for them.
///
/// The types come from the texts as they were read. `SDL` is made of `include_str!` of the same files in the
/// same order, each followed by a newline, because that is how stable Rust learns that the crate depends on
/// them: the compiler cannot see what a macro reads.
pub(crate) fn expand(paths: Punctuated<LitStr, Token![,]>, manifest_dir: &Path) -> Result<Tokens> {
    if paths.is_empty() {
        let message = "schema! needs at least one schema file, such as schema!(\"schema/query.graphqls\")";
        return Err(Error::new(Span::call_site(), message));
    }
    let mut sources = Vec::new();
    let mut includes = Tokens::new();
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
        let full = manifest_dir.join(&file);
        let text = std::fs::read_to_string(&full).map_err(|error| {
            let message = format!(
                "cannot read the schema file `{}`: {error}. Paths are relative to the Cargo.toml of this package \
                 ({}), and every file must be listed",
                file.display(),
                manifest_dir.display()
            );
            Error::new_spanned(path, message)
        })?;
        sources.push((file, text));
        includes.extend(
            quote! { ::core::include_str!(::core::concat!(::core::env!("CARGO_MANIFEST_DIR"), "/", #path)), "\n", },
        );
    }
    let sources: Vec<_> = sources.iter().map(|(file, text)| (file, text.as_str())).collect();
    let code = cortenql_codegen::generate_from_sources(&sources)
        .map_err(|error| Error::new(Span::call_site(), format!("the schema is not valid: {error}")))?;
    let items: Tokens = code.parse().map_err(|error| {
        Error::new(Span::call_site(), format!("the code generated for the schema is not valid Rust: {error}"))
    })?;
    Ok(quote! {
        /// The schema that these types are generated from: the listed files in their order, each followed by a
        /// newline.
        pub const SDL: &str = ::core::concat!(#includes);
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
                std::fs::write(directory.join(file), text).unwrap();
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
    fn no_files() {
        let error = Package::new("none", &[]).expand("").unwrap_err();
        assert!(error.starts_with("schema! needs at least one schema file"), "{error}");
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
