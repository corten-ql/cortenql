//! `cortenql new`: a service with one module that runs right away.
use std::path::Path;

use crate::files::{fill, write_new};
use crate::{name, Result};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// The release that this program is a part of. Without one, services use the main branch.
const TAG: Option<&str> = option_env!("CORTENQL_TAG");

/// Creates the service in a new folder of `parent`, and says how to run it.
pub fn create(parent: &Path, name: &str, cortenql_path: Option<&Path>) -> Result<String> {
    name::check(name)?;
    if name == "greetings" {
        return Err("a new service has a module `greetings`, so it needs another name itself".into());
    }
    let cortenql = match cortenql_path {
        Some(path) if !path.join("Cargo.toml").is_file() => {
            return Err(format!("there is no Cargo.toml in {}", path.display()).into())
        }
        Some(path) => source("path", &std::path::absolute(path)?.display().to_string()),
        None => released(TAG),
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

/// The framework of a release on GitHub, so that it fits the templates of this program.
fn released(tag: Option<&str>) -> String {
    let latest = source("git", REPOSITORY);
    tag.map_or(latest.clone(), |tag| latest.replace(" }", &format!(", tag = \"{tag}\" }}")))
}

/// Where Cargo gets the framework, as the value of a dependency.
fn source(kind: &str, place: &str) -> String {
    format!("{{ {kind} = {} }}", toml_edit::Value::from(place).to_string().trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_service_does_not_replace_a_folder() {
        let folder = tempfile::tempdir().unwrap();
        create(folder.path(), "my-app", None).unwrap();
        assert!(create(folder.path(), "my-app", None).unwrap_err().to_string().contains("already there"));
        assert!(create(folder.path(), "greetings", None).is_err());
    }
}
