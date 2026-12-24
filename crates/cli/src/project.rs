//! `cortenql new`: a service with one module that runs right away.
use std::path::Path;

use crate::files::{fill, write_new};
use crate::{name, Result};

/// All packages of CortenQL have the same version, so this framework fits the templates.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Creates the service in a new folder of `parent`, and says how to run it.
pub fn create(parent: &Path, name: &str, cortenql_path: Option<&Path>) -> Result<String> {
    name::check_service(name)?;
    let cortenql = match cortenql_path {
        Some(path) => {
            if !has_cortenql(path) {
                return Err(format!("{} is not the folder of the crate `cortenql`", path.display()).into());
            }
            let path = toml_edit::Value::from(std::path::absolute(path)?.display().to_string());
            format!("{{ path = {path} }}")
        }
        None => format!("\"{VERSION}\""),
    };
    let module = [("name", "greetings")];
    let files = [
        (".gitignore", "/target/\n".to_owned()),
        (
            "Cargo.toml",
            fill(include_str!("../templates/app/Cargo.toml.txt"), &[("name", name), ("cortenql", &cortenql)]),
        ),
        ("src/main.rs", include_str!("../templates/app/main.rs.txt").to_owned()),
        ("src/server.rs", include_str!("../templates/app/server.rs.txt").to_owned()),
        ("modules/greetings/Cargo.toml", fill(include_str!("../templates/module/Cargo.toml.txt"), &module)),
        ("modules/greetings/schema/greetings.graphqls", include_str!("../templates/app/greetings.graphqls").to_owned()),
        ("modules/greetings/src/lib.rs", include_str!("../templates/app/greetings.rs.txt").to_owned()),
    ];
    write_new(&parent.join(name), &files.map(|(path, text)| (path.to_owned(), text)))?;
    Ok(format!(
        "Created the service {name}. To run it:

    cd {name}
    cargo run

Then open http://localhost:8080/graphiql and try {{ greeting }}.
To add a module, run `cortenql add module films` in the folder."
    ))
}

/// Whether a folder has the crate `cortenql`, and not the repository around it or another crate.
fn has_cortenql(folder: &Path) -> bool {
    let manifest = std::fs::read_to_string(folder.join("Cargo.toml")).unwrap_or_default();
    let manifest = manifest.parse::<toml_edit::DocumentMut>().unwrap_or_default();
    manifest.get("package").and_then(|package| package.get("name")?.as_str()) == Some("cortenql")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_service_does_not_replace_a_folder() {
        let folder = tempfile::tempdir().unwrap();
        create(folder.path(), "my-app", None).unwrap();
        assert!(create(folder.path(), "my-app", None).unwrap_err().to_string().contains("already there"));
    }

    #[test]
    fn a_service_that_cargo_cannot_build_is_not_created() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["greetings", "build", "con", "com1"] {
            assert!(create(folder.path(), name, None).is_err(), "{name}");
        }
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        for path in [crates.parent().unwrap(), &crates.join("engine"), &crates.join("missing")] {
            assert!(create(folder.path(), "my-app", Some(path)).is_err(), "{}", path.display());
        }
        create(folder.path(), "my-app", Some(&crates.join("cortenql"))).unwrap();
    }
}
