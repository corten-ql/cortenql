//! `cortenql add module`: a new crate in `modules`, which the app depends on and composes.
use std::error::Error;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;

use syn::visit::{self, Visit};
use syn::{Attribute, Expr, ExprCall, ExprPath, Item as Code, ItemMod, UseTree};
use toml_edit::{DocumentMut, InlineTable, Item, Value};

use crate::files::{check_is_new, fill, open, read, replace, write, write_new};
use crate::{name, schema, Result};

/// Adds a module to the app that `folder` is in, and says what to do next.
pub fn add(folder: &Path, name: &str) -> Result<String> {
    check_name(name)?;
    let Some(app) = find_app(folder) else {
        return Err("there is no service here. Go to its folder, or create one with `cortenql new my-app`".into());
    };
    // Before the manifest is locked, because Windows does not let Cargo read it then.
    let packages = packages(app);
    let manifest_path = app.join("Cargo.toml");
    // The file stays open, so that a second `cortenql add module` starts when this one is done.
    let (manifest_file, old_manifest) = open(&manifest_path)?;
    validate_module(app, name, &old_manifest, &packages)?;

    // Nothing is wrong with the module. From here on, only reading and writing files can fail.
    let crate_name = name::in_code(name);
    let field = name::field(name);
    let manifest = add_dependency(&old_manifest, name)?;
    let main_path = app.join("src/main.rs");
    let old_main = read(&main_path)?;
    let main = add_to_compose(&old_main, &crate_name);

    let module = module_folder(app, name);
    write_new(&module, &module_files(name))?;
    let written = write_app(&manifest_file, &manifest_path, &manifest, &main_path, main.as_deref());
    if let Err(error) = written {
        // Half a module would be in the way of the next try. What cannot be written now was not changed before either.
        let _ = write(&main_path, &old_main);
        let _ = replace(&manifest_file, &manifest_path, &old_manifest);
        let _ = fs::remove_dir_all(module);
        return Err(error);
    }

    let next_step = if main.is_some() {
        "The app composes it in src/main.rs.".to_owned()
    } else {
        format!("One step is left: add `{crate_name}::module()` to the modules that the app composes.")
    };
    Ok(format!(
        "Added the module {name}. {next_step}

    modules/{name}/schema/{name}.graphqls   its part of the schema
    modules/{name}/src/lib.rs   its resolvers

Run `cargo run` and try {{ {field} }}."
    ))
}

/// Refuses a name that a module cannot have in any service.
fn check_name(name: &str) -> Result<()> {
    name::check(name)?;
    // `module!` generates a function with this name in the crate.
    if name::in_code(name) == "module" {
        return Err("a module cannot have the name `module`".into());
    }
    Ok(())
}

/// Checks everything that can be wrong with a new module in this app, and changes nothing. The first mistake is the
/// error.
///
/// The manifest of the app is given as text, because Windows does not let anybody read a locked file again.
fn validate_module(app: &Path, name: &str, manifest: &str, packages: &[Package]) -> Result<()> {
    check_dependencies(&parse_manifest(manifest)?, name)?;
    check_workspace(app, manifest)?;
    check_packages(packages, name)?;
    check_source_files(app, name)?;
    check_query_field(app, name)?;
    check_main(app, name)?;
    check_is_new(&module_folder(app, name))
}

/// The folder of a module.
fn module_folder(app: &Path, name: &str) -> PathBuf {
    app.join("modules").join(name)
}

/// Refuses a name that another package of the workspace has.
fn check_packages(packages: &[Package], name: &str) -> Result<()> {
    for Package { name: package, manifest } in packages {
        if package == name {
            return Err(format!("the workspace already has a package with the name {name}: {manifest}").into());
        }
    }
    Ok(())
}

/// Refuses a crate that a file or a folder in the source of the app would hide.
fn check_source_files(app: &Path, name: &str) -> Result<()> {
    let crate_name = name::in_code(name);
    let source = app.join("src");
    if source.join(format!("{crate_name}.rs")).exists() || source.join(&crate_name).exists() {
        return Err(format!("the app has a file or folder src/{crate_name}, which hides a crate with this name").into());
    }
    Ok(())
}

/// Refuses a module whose first field is already in the schema of the service.
fn check_query_field(app: &Path, name: &str) -> Result<()> {
    let field = name::field(name);
    if let Some(owner) = schema::owner_of_query_field(app, &field)? {
        let message = format!("{owner} already has the field `{field}` of Query, which a module {name} starts with");
        return Err(message.into());
    }
    Ok(())
}

/// Refuses a crate whose name means something else in `src/main.rs`, if the module is added there.
fn check_main(app: &Path, name: &str) -> Result<()> {
    let crate_name = name::in_code(name);
    let main = read(&app.join("src/main.rs"))?;
    if start_of_compose_list(&main).is_some() && declares(&main, &crate_name) {
        return Err(
            format!("src/main.rs already has something with the name `{crate_name}`, which hides the crate").into()
        );
    }
    Ok(())
}

/// The files of a new module: the path of each in the folder of the module, and its text.
fn module_files(name: &str) -> [(String, String); 3] {
    let (crate_name, field, marker) = (name::in_code(name), name::field(name), name::marker(name));
    let values = [("name", name), ("crate", &*crate_name), ("field", &*field), ("marker", &*marker)];
    let manifest = fill(include_str!("../templates/module/Cargo.toml.txt"), &values);
    let schema = fill(include_str!("../templates/module/schema.graphqls"), &values);
    let lib = fill(include_str!("../templates/module/lib.rs.txt"), &values);
    [("Cargo.toml".to_owned(), manifest), (format!("schema/{name}.graphqls"), schema), ("src/lib.rs".to_owned(), lib)]
}

/// Writes the files of the app that name the module. `main` is `None` if `src/main.rs` stays as it is.
fn write_app(
    manifest_file: &fs::File,
    manifest_path: &Path,
    manifest: &str,
    main_path: &Path,
    main: Option<&str>,
) -> Result<()> {
    replace(manifest_file, manifest_path, manifest)?;
    if let Some(main) = main {
        write(main_path, main)?;
    }
    Ok(())
}

/// The service that a folder is in. A program with a folder `modules` goes first, because a module or a tool of the
/// service can be a program too.
fn find_app(folder: &Path) -> Option<&Path> {
    let mut nearest_program = None;
    for folder in folder.ancestors() {
        if !folder.join("Cargo.toml").is_file() || !folder.join("src/main.rs").is_file() {
            continue;
        }
        if folder.join("modules").is_dir() {
            return Some(folder);
        }
        if nearest_program.is_none() {
            nearest_program = Some(folder);
        }
    }
    nearest_program
}

/// Checks that a module can take the framework from the workspace, so that all crates of the service use the same
/// one. As for Cargo, the workspace is in the folder of the app or in one above it.
fn check_workspace(app: &Path, manifest: &str) -> Result<()> {
    for folder in app.ancestors() {
        let path = folder.join("Cargo.toml");
        let text = if folder == app { Ok(manifest.to_owned()) } else { fs::read_to_string(&path) };
        let Ok(text) = text else { continue };
        let manifest: DocumentMut = text.parse().map_err(|error| format!("{}: {error}", path.display()))?;
        let Some(workspace) = manifest.get("workspace") else { continue };
        if workspace.get("dependencies").and_then(|shared| shared.get("cortenql")).is_none() {
            return Err(missing_framework(&path));
        }
        return Ok(());
    }
    Err(missing_framework(&app.join("Cargo.toml")))
}

/// A package in the workspace of the app.
struct Package {
    name: String,
    /// The path of its `Cargo.toml`.
    manifest: String,
}

/// All packages in the workspace of the app. Cargo refuses two with one name, also if the
/// app depends on neither. Empty if Cargo cannot read the workspace, which is not the fault of the new module.
fn packages(app: &Path) -> Vec<Package> {
    let mut cargo = Command::new("cargo");
    cargo.args(["metadata", "--no-deps", "--format-version", "1"]).current_dir(app);
    let output = cargo.output().map(|output| output.stdout).unwrap_or_default();
    let metadata: serde_json::Value = serde_json::from_slice(&output).unwrap_or_default();
    let mut packages = vec![];
    for package in metadata["packages"].as_array().into_iter().flatten() {
        if let (Some(name), Some(manifest)) = (package["name"].as_str(), package["manifest_path"].as_str()) {
            packages.push(Package { name: name.to_owned(), manifest: manifest.to_owned() });
        }
    }
    packages
}

fn missing_framework(manifest: &Path) -> Box<dyn Error> {
    let manifest = manifest.display();
    format!("{manifest} has no `cortenql` under [workspace.dependencies]. Add it there, so that the modules can use it")
        .into()
}

/// The manifest of the app, from its text.
fn parse_manifest(source: &str) -> Result<DocumentMut> {
    source.parse().map_err(|error| format!("Cargo.toml: {error}").into())
}

/// The manifest of the app with a dependency on the module.
fn add_dependency(source: &str, name: &str) -> Result<String> {
    let mut manifest = parse_manifest(source)?;
    let dependencies = manifest.entry("dependencies").or_insert(toml_edit::table());
    let dependencies = dependencies.as_table_like_mut().expect("`dependencies` is a table");
    let path = InlineTable::from_iter([("path", format!("modules/{name}"))]);
    dependencies.insert(name, Item::Value(Value::InlineTable(path)));
    let manifest = manifest.to_string();
    // toml_edit writes the line endings of Unix.
    Ok(if source.contains("\r\n") { manifest.replace("\r\n", "\n").replace('\n', "\r\n") } else { manifest })
}

/// Refuses a name that the app or one of its dependencies has already, and a manifest that no dependency can be added to.
fn check_dependencies(manifest: &DocumentMut, name: &str) -> Result<()> {
    let is_taken_by = |other: &str| name::in_code(other) == name::in_code(name);
    let app = manifest.get("package").and_then(|package| package.get("name")?.as_str());
    if app.is_some_and(is_taken_by) {
        return Err(format!("the app itself has the name {name}").into());
    }
    for Dependency { name_in_code, package } in dependencies(manifest) {
        if is_taken_by(name_in_code) || package.is_some_and(is_taken_by) {
            return Err(format!("the app already depends on a crate with the name {name}").into());
        }
    }
    if manifest.get("dependencies").is_some_and(|dependencies| !dependencies.is_table_like()) {
        return Err("Cargo.toml: `dependencies` is not a table".into());
    }
    Ok(())
}

struct Dependency<'a> {
    name_in_code: &'a str,
    /// The name of the package, if it is another one.
    package: Option<&'a str>,
}

/// All dependencies of a package, also those for tests or for one system.
fn dependencies(manifest: &DocumentMut) -> Vec<Dependency<'_>> {
    // The tables with dependencies are in the manifest itself, and again in the table of each system.
    let mut places = vec![manifest.as_item()];
    if let Some(systems) = manifest.get("target").and_then(Item::as_table_like) {
        for (_, system) in systems.iter() {
            places.push(system);
        }
    }
    let mut found = vec![];
    for place in places {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(table) = place.get(kind).and_then(Item::as_table_like) else { continue };
            for (name_in_code, dependency) in table.iter() {
                let package = dependency.get("package").and_then(Item::as_str);
                found.push(Dependency { name_in_code, package });
            }
        }
    }
    found
}

/// Where the list of `compose([..])` starts in the source of the app, after its bracket. Nothing if the call is not
/// there, or if there are several calls, because only the author knows which one is the service.
fn start_of_compose_list(source: &str) -> Option<usize> {
    let mut calls = ComposeCalls { brackets: Vec::new() };
    calls.visit_file(&syn::parse_file(source).ok()?);
    let [Some(bracket)] = &calls.brackets[..] else { return None };
    // The positions are wrong if the file starts with something that is not Rust, which syn leaves out.
    if source.get(bracket.clone()) != Some("[") {
        return None;
    }
    Some(bracket.end)
}

/// The source of the app with the module as the first one in `compose([..])`. Nothing if there is no such list that the
/// module can be added to. The first place is the only one that needs no look at what else is in the list.
fn add_to_compose(source: &str, crate_name: &str) -> Option<String> {
    let (before, after) = source.split_at(start_of_compose_list(source)?);
    let is_empty = after.trim_start().starts_with(']');
    let comma = if is_empty { "" } else { "," };
    let module = format!("{crate_name}::module(){comma}");
    if let Some(indentation) = first_indentation(after) {
        return Some(format!("{before}{indentation}{module}{after}"));
    }
    let space = if after.starts_with(']') { "" } else { " " };
    Some(format!("{before}{module}{space}{after}"))
}

/// The end of the line and the spaces in front of the first module, if the list has a line for each module. `list` is the
/// source after the bracket that opens the list.
fn first_indentation(list: &str) -> Option<&str> {
    let line_end = list.find('\n')?;
    if !list[..line_end].trim().is_empty() {
        return None;
    }
    let next_line = &list[line_end + 1..];
    let spaces = next_line.len() - next_line.trim_start_matches([' ', '\t']).len();
    Some(&list[..line_end + 1 + spaces])
}

/// Whether a source has a module with this name or gives it to something else, as in `use movies as films`. The name
/// then means that and not the crate.
fn declares(source: &str, crate_name: &str) -> bool {
    fn imports(tree: &UseTree, name: &str) -> bool {
        match tree {
            UseTree::Path(path) => imports(&path.tree, name),
            UseTree::Name(import) => import.ident == name,
            UseTree::Rename(import) => import.rename == name,
            UseTree::Group(group) => group.items.iter().any(|tree| imports(tree, name)),
            UseTree::Glob(_) => false,
        }
    }
    syn::parse_file(source).is_ok_and(|file| {
        file.items.iter().any(|item| match item {
            Code::Mod(module) => module.ident == crate_name,
            Code::Use(import) => imports(&import.tree, crate_name),
            Code::ExternCrate(import) => import.rename.as_ref().is_some_and(|(_, name)| name == crate_name),
            _ => false,
        })
    })
}

/// The calls of `compose` outside of tests.
struct ComposeCalls {
    /// For each call, where the bracket of its list is in the source, or `None` if it has no list.
    brackets: Vec<Option<Range<usize>>>,
}

impl<'ast> Visit<'ast> for ComposeCalls {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        let is_compose =
            |function: &ExprPath| function.path.segments.last().is_some_and(|name| name.ident == "compose");
        if matches!(&*call.func, Expr::Path(function) if is_compose(function)) {
            self.brackets.push(match call.args.first() {
                Some(Expr::Array(modules)) => Some(modules.bracket_token.span.open().byte_range()),
                _ => None,
            });
        }
        visit::visit_expr_call(self, call);
    }
    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        let is_test = |attribute: &Attribute| {
            attribute.path().is_ident("cfg")
                && attribute.parse_args::<syn::Path>().is_ok_and(|path| path.is_ident("test"))
        };
        if !module.attrs.iter().any(is_test) {
            visit::visit_item_mod(self, module);
        }
    }
}

#[cfg(test)]
mod tests;
