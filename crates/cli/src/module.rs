//! `cortenql add module`: a new crate in `modules`, which the app depends on and composes.
use std::fs;
use std::path::Path;

use toml_edit::{DocumentMut, InlineTable, Item, Value};

use crate::files::{fill, write_new};
use crate::{name, schema, Result};

/// Adds a module to the app that `folder` is in, and says what to do next.
pub fn add(folder: &Path, name: &str) -> Result<String> {
    name::check(name)?;
    let crate_name = name::in_code(name);
    // `module!` generates a function with this name in the crate.
    if crate_name == "module" {
        return Err("a module cannot have the name `module`".into());
    }
    let app = folder
        .ancestors()
        .find(|folder| folder.join("Cargo.toml").is_file() && folder.join("src/main.rs").is_file())
        .ok_or("there is no service here. Go to its folder, or create one with `cortenql new my-app`")?;

    // Everything that can be refused is checked before the first file is written.
    let manifest_path = app.join("Cargo.toml");
    let manifest = add_dependency(&fs::read_to_string(&manifest_path)?, name)?;
    if app.join(format!("src/{crate_name}.rs")).exists() || app.join("src").join(&crate_name).exists() {
        return Err(format!("the app has a file or folder src/{crate_name}, which hides a crate with this name").into());
    }
    let (field, marker) = (name::field(name), name::marker(name));
    if let Some(owner) = schema::owner_of_query_field(app, &field)? {
        return Err(
            format!("{owner} already has the field `{field}` of Query, which a module {name} starts with").into()
        );
    }
    let main_path = app.join("src/main.rs");
    let main = add_to_compose(&fs::read_to_string(&main_path)?, &crate_name);

    let values = [("name", name), ("crate", &*crate_name), ("field", &*field), ("marker", &*marker)];
    let files = [
        ("Cargo.toml".to_owned(), include_str!("../templates/module/Cargo.toml.txt")),
        (format!("schema/{name}.graphqls"), include_str!("../templates/module/schema.graphqls")),
        ("src/lib.rs".to_owned(), include_str!("../templates/module/lib.rs.txt")),
    ];
    write_new(&app.join("modules").join(name), &files.map(|(path, text)| (path, fill(text, &values))))?;
    fs::write(manifest_path, manifest)?;

    let composed = match main {
        Some(main) => {
            fs::write(main_path, main)?;
            "The app composes it in src/main.rs.".to_owned()
        }
        None => format!("One step is left: add `{crate_name}::module()` to the modules that the app composes."),
    };
    Ok(format!(
        "Added the module {name}. {composed}

    modules/{name}/schema/{name}.graphqls   its part of the schema
    modules/{name}/src/lib.rs   its resolvers

Run `cargo run` and try {{ {field} }}."
    ))
}

/// The manifest of the app with a dependency on the module.
fn add_dependency(manifest: &str, name: &str) -> Result<String> {
    let mut manifest: DocumentMut = manifest.parse().map_err(|error| format!("Cargo.toml: {error}"))?;
    // The module takes the framework from here, so that all crates of the service use the same one.
    let shared = manifest.get("workspace").and_then(|workspace| workspace.get("dependencies")?.get("cortenql"));
    if shared.is_none() {
        return Err("the Cargo.toml of the app has no `cortenql` under [workspace.dependencies]. \
                    Add it there, so that the modules can use it"
            .into());
    }
    let taken = |other: &str| name::in_code(other) == name::in_code(name);
    let package = manifest.get("package").and_then(|package| package.get("name")?.as_str());
    if package.is_some_and(taken) {
        return Err(format!("the app itself has the name {name}").into());
    }
    if dependencies(&manifest).any(|(other, package)| taken(other) || package.is_some_and(taken)) {
        return Err(format!("the app already depends on a crate with the name {name}").into());
    }
    let dependencies = manifest.entry("dependencies").or_insert(toml_edit::table());
    let dependencies = dependencies.as_table_like_mut().ok_or("Cargo.toml: `dependencies` is not a table")?;
    let path = InlineTable::from_iter([("path", format!("modules/{name}"))]);
    dependencies.insert(name, Item::Value(Value::InlineTable(path)));
    Ok(manifest.to_string())
}

/// All dependencies of a package, also those for tests or for one system: the name in the code, and the name of the
/// package if it is another one.
fn dependencies(manifest: &DocumentMut) -> impl Iterator<Item = (&str, Option<&str>)> {
    let systems = manifest.get("target").and_then(Item::as_table_like).into_iter().flat_map(|systems| systems.iter());
    std::iter::once(manifest.as_item())
        .chain(systems.map(|(_, system)| system))
        .flat_map(|item| ["dependencies", "dev-dependencies", "build-dependencies"].map(|kind| item.get(kind)))
        .flat_map(|table| table.and_then(Item::as_table_like))
        .flat_map(|table| table.iter())
        .map(|(name, item)| (name, item.get("package").and_then(Item::as_str)))
}

/// The source of the app with the module as the first one in `compose([..])`, or nothing if the call is not there.
/// The first place is the only one that needs no look at what else is in the list.
fn add_to_compose(source: &str, crate_name: &str) -> Option<String> {
    const CALL: &str = "compose([";
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        if let (Some(column), false) = (line.find(CALL), line.trim_start().starts_with("//")) {
            let (before, after) = source.split_at(start + column + CALL.len());
            // In a list with a line for each module, the new one gets the indentation of the next line.
            let indentation = after.strip_prefix("\r\n").or(after.strip_prefix('\n')).map(|next| {
                let end = next.len() - next.trim_start_matches([' ', '\t']).len();
                format!("\n{}", &next[..end])
            });
            let space = if after.starts_with(']') || indentation.is_some() { "" } else { " " };
            let comma = if after.starts_with(']') { "" } else { "," };
            let indentation = indentation.unwrap_or_default();
            return Some(format!("{before}{indentation}{crate_name}::module(){comma}{space}{after}"));
        }
        start += line.len();
    }
    None
}

#[cfg(test)]
mod tests;
