//! [`build`]: generates the types of a package in its build script.
use std::path::{Path, PathBuf};

use crate::generate_package;
use crate::sources::{source_fingerprint, watched_paths};

/// Generates what `cortenql::schema!()` generates, but into a file, so that an IDE can open the types like any other
/// code. Call it in the build script of a module, and `cortenql::module!` includes the file:
///
/// ```ignore
/// // build.rs, with `cortenql` in the [build-dependencies] of the Cargo.toml too
/// fn main() {
///     cortenql::build();
/// }
///
/// // src/lib.rs
/// cortenql::module!();
/// ```
///
/// The file is `schema.rs` in the `OUT_DIR` of the package. Code without `module!` can include it from there.
///
/// Cargo runs the build script again when a file in one of the `schema` folders is added, changed or removed. It does not
/// notice a new folder. `module!` does when the module is compiled again, and makes the types itself until then. If the
/// schema cannot be read or is not valid, the build fails with a message that names the file.
pub fn build() {
    if let Err(message) = build_types() {
        // Cargo reads one line for each instruction, and fails the build if there is an error.
        for line in message.lines() {
            println!("cargo::error={line}");
        }
    }
}

/// Writes the types, and tells Cargo when to do it again and where they are.
fn build_types() -> Result<(), String> {
    let manifest_dir = directory("CARGO_MANIFEST_DIR")?;
    // First, so that Cargo runs the script again after a mistake in a schema is corrected.
    for path in watched_paths(&manifest_dir) {
        println!("cargo::rerun-if-changed={}", path.display());
    }
    let out_dir = directory("OUT_DIR")?;
    let file = write_types(&manifest_dir, &out_dir)?;
    // How `module!` learns that there is a file.
    println!("cargo::rustc-env=CORTENQL_SCHEMA={}", file.display());
    println!("cargo::rustc-env=CORTENQL_SCHEMA_SOURCES={}", source_fingerprint(&manifest_dir)?);
    Ok(())
}

/// A folder that Cargo names in an environment variable.
fn directory(variable: &str) -> Result<PathBuf, String> {
    let Some(path) = std::env::var_os(variable) else {
        return Err(format!("Cargo did not set {variable}"));
    };
    Ok(PathBuf::from(path))
}

fn write_types(manifest_dir: &Path, out_dir: &Path) -> Result<PathBuf, String> {
    let file = out_dir.join("schema.rs");
    std::fs::write(&file, generate_package(manifest_dir)?)
        .map_err(|error| format!("cannot write the generated types to `{}`: {error}", file.display()))?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_has_the_types_and_a_mistake_names_the_schema_file() {
        let app = std::env::temp_dir().join(format!("cortenql-build-{}", std::process::id()));
        let (films, planets) = (app.join("modules/films"), app.join("modules/planets"));
        for module in [&films, &planets] {
            std::fs::create_dir_all(module.join("schema")).unwrap();
            std::fs::write(module.join("Cargo.toml"), "").unwrap();
        }
        std::fs::write(app.join("Cargo.toml"), "").unwrap();
        std::fs::write(films.join("schema/film.graphqls"), "type Film { planet: Planet }").unwrap();
        std::fs::write(planets.join("schema/planet.graphqls"), "type Planet { name: String }").unwrap();

        write_types(&films, &app).unwrap();
        let code = std::fs::read_to_string(app.join("schema.rs")).unwrap();
        assert!(code.starts_with("// Generated from the GraphQL schema."), "{code}");
        assert!(code.contains("pub struct Film =") && code.contains("pub struct Planet ="), "{code}");
        assert!(code.contains("SCHEMA_FILES: &[&str] = &[\"schema/film.graphqls\"];"), "{code}");

        // The app has no folder `schema`, and Cargo would build again each time if it had to watch one.
        let watched = [films.join("schema"), planets.join("schema"), app.join("Cargo.toml")];
        assert_eq!(watched.to_vec(), watched_paths(&films));

        std::fs::write(films.join("schema/film.graphqls"), "type Film {").unwrap();
        let error = write_types(&films, &app).unwrap_err();
        assert!(error.starts_with("the schema is not valid") && error.contains("schema/film.graphqls"), "{error}");
        std::fs::remove_dir_all(&app).unwrap();
    }
}
