//! `cortenql new`: a service with one module that runs right away.
use std::path::{Component, Path, PathBuf};

use crate::files::{fill, write_new};
use crate::{name, Result};

/// All packages of CortenQL have the same version, so this framework fits the templates.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Creates the service in a new folder of `parent`, and says how to run it.
pub fn create(parent: &Path, name: &str, cortenql_path: Option<&Path>) -> Result<String> {
    name::check_service(name)?;
    check_workspaces(parent, name)?;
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

/// Refuses a service if a workspace in a folder above takes it or its module for a member. It is a workspace itself, and
/// Cargo refuses both if one is in the other.
fn check_workspaces(parent: &Path, name: &str) -> Result<()> {
    let service = std::path::absolute(parent)?.join(name);
    for folder in service.ancestors().skip(1) {
        let path = folder.join("Cargo.toml");
        let manifest = std::fs::read_to_string(&path).unwrap_or_default();
        let manifest = manifest.parse::<toml_edit::DocumentMut>().unwrap_or_default();
        let has = |package: &Path, key: &str, fits: fn(&Path, &Path) -> bool| {
            let paths = manifest.get("workspace").and_then(|workspace| workspace.get(key)?.as_array());
            let within = package.strip_prefix(folder).unwrap_or(package);
            paths.is_some_and(|paths| {
                paths.iter().filter_map(|path| path.as_str()).any(|path| fits(within, &shortest(path)))
            })
        };
        let starts_with = |service: &Path, folder: &Path| service.starts_with(folder);
        // For Cargo, a member that is given without a pattern is one even if it is excluded.
        let is_excluded = |package| has(package, "exclude", starts_with) && !has(package, "members", starts_with);
        let packages = [service.clone(), service.join("modules/greetings")];
        if packages.iter().any(|package| has(package, "members", fits_pattern) && !is_excluded(package)) {
            let path = path.display();
            return Err(format!(
                "the workspace of {path} has {name} as a member, but a service is a workspace itself. \
                 Add its folder to `exclude` there, or create it somewhere else"
            )
            .into());
        }
    }
    Ok(())
}

/// Whether a path fits a member of a workspace such as `crates/*`, with the rules of Cargo.
fn fits_pattern(path: &Path, pattern: &Path) -> bool {
    let options = glob::MatchOptions { require_literal_separator: true, ..Default::default() };
    let pattern = pattern.to_str().and_then(|pattern| glob::Pattern::new(pattern).ok());
    pattern.is_some_and(|pattern| pattern.matches_path_with(path, options))
}

/// `apps/my-app` for `./apps/../apps/my-app`.
fn shortest(path: &str) -> PathBuf {
    Path::new(path).components().fold(PathBuf::new(), |mut shortest, component| {
        match component {
            Component::CurDir => {}
            Component::ParentDir if shortest.file_name().is_some() => {
                shortest.pop();
            }
            component => shortest.push(component),
        }
        shortest
    })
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
    fn a_workspace_does_not_take_the_service() {
        let folder = tempfile::tempdir().unwrap();
        let apps = folder.path().join("apps");
        std::fs::create_dir(&apps).unwrap();
        for (workspace, is_created) in [
            ("members = ['./apps/*']", false),
            ("members = ['apps/my-*', 'x']", false),
            ("members = ['apps/my-app']", false),
            ("members = ['app?/my-ap[a-z]']", false),
            ("members = ['a*/*-*']", false),
            ("members = ['**/my-app']", false),
            ("members = ['x/../apps/my-app']", false),
            ("members = ['*', 'apps/other']", true),
            ("members = ['apps/*']\nexclude = ['./apps/my-app']", true),
            ("members = ['**/modules/*']", false),
            ("members = ['apps/my-app']\nexclude = ['apps/my-app']", false),
        ] {
            std::fs::write(folder.path().join("Cargo.toml"), format!("[workspace]\n{workspace}")).unwrap();
            assert_eq!(is_created, create(&apps, "my-app", None).is_ok(), "{workspace}");
            let _ = std::fs::remove_dir_all(apps.join("my-app"));
        }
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
