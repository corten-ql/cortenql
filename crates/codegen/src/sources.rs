//! [`find_sources`]: the schema files that the types of a package are generated from.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use cortenql_graphql::schema_files::schema_files;

/// One schema file.
pub struct Source {
    /// Relative to the `Cargo.toml` of the package, with `/` between its parts if it was found in a folder.
    pub path: String,
    /// What is in the file.
    pub text: String,
    /// Whether the file belongs to the package that is compiled.
    pub is_own: bool,
}
impl Source {
    /// Reads the file at `path`, which starts at `manifest_dir`. The error says what to do if it cannot be read.
    pub fn read(manifest_dir: &Path, path: String, is_own: bool) -> Result<Self, String> {
        let text = std::fs::read_to_string(manifest_dir.join(&path)).map_err(|error| {
            format!(
                "cannot read the schema file `{path}`: {error}. Paths are relative to the Cargo.toml of this package ({})",
                manifest_dir.display()
            )
        })?;
        Ok(Self { path, text, is_own })
    }
}

/// The schema files of the app that this package is part of, in an order that is the same for all its modules.
///
/// The modules of an app are the packages in its folder `modules`, and the app can have a `schema` folder too. A
/// package that is not in a folder `modules` of another package is an app itself.
pub fn find_sources(manifest_dir: &Path) -> Result<Vec<Source>, String> {
    let (server_dir, packages) = find_packages(manifest_dir);
    let mut sources = Vec::new();
    for package in packages {
        // A package whose name is not UTF-8 cannot be written into a path of the code.
        let Some(to_package) = path_to_package(&package, manifest_dir, server_dir) else { continue };
        let schema_dir = package.join("schema");
        if !schema_dir.is_dir() {
            continue;
        }
        let is_own = package == manifest_dir;
        let graphql_files = schema_files(&schema_dir)
            .map_err(|error| format!("cannot read the schema folder `{}`: {error}", schema_dir.display()))?;
        for graphql_file in graphql_files {
            let path = format!("{to_package}schema/{graphql_file}");
            sources.push(Source::read(manifest_dir, path, is_own)?);
        }
    }
    Ok(sources)
}

/// A short text that is another one if [`find_sources`] finds other paths. [`build`](crate::build) gives it to `module!`,
/// which compares it to see whether there are files that the build script did not know of.
///
/// It goes through an environment variable of the compiler. The paths themselves can be longer than the system allows
/// there, and then the compiler does not start.
pub fn source_fingerprint(manifest_dir: &Path) -> Result<String, String> {
    let paths: Vec<_> = find_sources(manifest_dir)?.into_iter().map(|source| source.path).collect();
    let mut hasher = DefaultHasher::new();
    paths.hash(&mut hasher);
    Ok(format!("{:016x}", hasher.finish()))
}

/// The folder of the app that this package is part of, and the folders of all its packages.
fn find_packages(manifest_dir: &Path) -> (&Path, Vec<PathBuf>) {
    let server_dir = find_server(manifest_dir).unwrap_or(manifest_dir);
    // The server first, then its modules in the order of their names.
    let mut packages = vec![server_dir.to_owned()];
    let Ok(entries) = std::fs::read_dir(server_dir.join("modules")) else {
        return (server_dir, packages);
    };
    let mut modules = vec![];
    for entry in entries.flatten() {
        let folder = entry.path();
        if folder.join("Cargo.toml").is_file() {
            modules.push(folder);
        }
    }
    modules.sort();
    packages.extend(modules);
    (server_dir, packages)
}

/// The folder of the server that a module is part of. `None` for a package that is not a module: it is a server itself.
fn find_server(manifest_dir: &Path) -> Option<&Path> {
    let modules_dir = manifest_dir.parent()?;
    if modules_dir.file_name()? != "modules" {
        return None;
    }
    let server_dir = modules_dir.parent()?;
    // The folder can also just be called `modules`, and then what is next to the package has nothing to do with it.
    if !server_dir.join("Cargo.toml").is_file() {
        return None;
    }
    Some(server_dir)
}

/// What Cargo has to watch, so that the types of this package are generated again when they change.
///
/// Cargo looks at everything in a folder. A folder that does not exist counts as changed in every build, so only those
/// that are there are in the list. The `Cargo.toml` of the app is in it because a new module gets a line there. For other
/// new folders see [`source_fingerprint`].
pub(crate) fn watched_paths(manifest_dir: &Path) -> Vec<PathBuf> {
    let (server_dir, packages) = find_packages(manifest_dir);
    let mut watched = vec![];
    for package in packages {
        let schema_dir = package.join("schema");
        if schema_dir.is_dir() {
            watched.push(schema_dir);
        }
    }
    let manifest = server_dir.join("Cargo.toml");
    if manifest.exists() {
        watched.push(manifest);
    }
    watched
}

/// What to put in front of a file of `package`, so that its path starts at the folder of the package that is
/// compiled (`manifest_dir`). `None` if the name of `package` is not UTF-8.
///
/// Every path of a [`Source`] starts there, like the paths that are listed in `schema!("...")`: the generated
/// code includes each file with `CARGO_MANIFEST_DIR` and this path, and errors name the file by it. So the file
/// of another package needs the way to that package in front:
///
/// - nothing for the package itself;
/// - `../../` from a module to its server, because a module is in `modules/<name>` of the server;
/// - `modules/<name>/` from the server to a module;
/// - both from a module to another one, as in `../../modules/universe/`.
fn path_to_package(package: &Path, manifest_dir: &Path, server_dir: &Path) -> Option<String> {
    if package == manifest_dir {
        return Some(String::new());
    }
    let up_to_server = if manifest_dir == server_dir { "" } else { "../../" };
    if package == server_dir {
        return Some(up_to_server.to_owned());
    }
    let name = package.file_name()?.to_str()?;
    Some(format!("{up_to_server}modules/{name}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_package_has_modules() {
        let app = std::env::temp_dir().join(format!("cortenql-sources-{}", std::process::id()));
        let (films, planets) = (app.join("modules/films"), app.join("modules/planets"));
        for module in [&films, &planets] {
            std::fs::create_dir_all(module).unwrap();
            std::fs::write(module.join("Cargo.toml"), "").unwrap();
        }
        assert_eq!(find_packages(&films), (&*films, vec![films.clone()]));
        std::fs::write(app.join("Cargo.toml"), "").unwrap();
        assert_eq!(find_packages(&films), (&*app, vec![app.clone(), films.clone(), planets]));
        std::fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn the_fingerprint_is_short_and_changes_with_the_files() {
        let app = std::env::temp_dir().join(format!("cortenql-fingerprint-{}", std::process::id()));
        std::fs::create_dir_all(app.join("schema")).unwrap();
        let fingerprint = || source_fingerprint(&app).unwrap();
        let mut seen = vec![fingerprint()];
        for file in 0..20 {
            std::fs::write(app.join(format!("schema/{file}.graphqls")), "").unwrap();
            assert!(!seen.contains(&fingerprint()) && fingerprint().len() == 16);
            seen.push(fingerprint());
        }
        std::fs::write(app.join("schema/0.graphqls"), "type Film { title: String }").unwrap();
        assert_eq!(seen[20], fingerprint());
        std::fs::remove_dir_all(&app).unwrap();
    }

    #[test]
    fn the_path_to_a_package_starts_at_the_package_that_is_compiled() {
        let server = Path::new("/app");
        let (films, planets) = (server.join("modules/films"), server.join("modules/planets"));
        let to = |package: &Path, from: &Path| path_to_package(package, from, server).unwrap();
        assert_eq!("", to(&films, &films));
        assert_eq!("../../", to(server, &films));
        assert_eq!("../../modules/planets/", to(&planets, &films));
        assert_eq!("modules/films/", to(&films, server));
    }
}
