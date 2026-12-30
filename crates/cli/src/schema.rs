//! Which fields the modules of a service have already.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use apollo_parser::cst::Definition;
use apollo_parser::Parser;

use crate::files::read;
use crate::Result;

/// Who has a field of `Query`: a schema file of the app or of a module, or CortenQL itself. Fails if the service has
/// another query type, because a new module extends `Query`.
pub fn owner_of_query_field(app: &Path, field: &str) -> Result<Option<String>> {
    if matches!(field, "node" | "nodes") {
        return Ok(Some("CortenQL".to_owned()));
    }
    let mut owner = None;
    for file in schema_files(app) {
        let schema = read(&file)?;
        let file = file.display();
        if let Some(other) = query_type(&schema).filter(|name| name != "Query") {
            return Err(format!("{file} names the query type `{other}`, and a new module needs `Query`").into());
        }
        // The search goes on after the first owner, because a later file can name another query type.
        if owner.is_none() && query_fields(&schema).iter().any(|name| name == field) {
            owner = Some(file.to_string());
        }
    }
    Ok(owner)
}

/// The schema files of the app and of all its modules.
fn schema_files(app: &Path) -> Vec<PathBuf> {
    let mut folders = vec![app.join("schema")];
    if let Ok(modules) = fs::read_dir(app.join("modules")) {
        folders.extend(modules.flatten().map(|module| module.path().join("schema")));
    }
    let mut files = vec![];
    // A folder can have a link to one that it is in itself, and following that would never end.
    let mut seen = HashSet::new();
    while let Some(folder) = folders.pop() {
        let Ok(real_path) = folder.canonicalize() else { continue };
        if !seen.insert(real_path) {
            continue;
        }
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            // The files that CortenQL reads. A Mac can leave some that start with a dot and are not text.
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending == "graphqls" || ending == "graphql") {
                files.push(path);
            }
        }
    }
    files
}

/// The query type that a schema names in `schema { query: Root }`.
fn query_type(schema: &str) -> Option<String> {
    for definition in Parser::new(schema).parse().document().definitions() {
        let operations: Vec<_> = match definition {
            Definition::SchemaDefinition(schema) => schema.root_operation_type_definitions().collect(),
            Definition::SchemaExtension(schema) => schema.root_operation_type_definitions().collect(),
            _ => continue,
        };
        for operation in operations {
            if operation.operation_type().is_some_and(|kind| kind.query_token().is_some()) {
                return Some(operation.named_type()?.name()?.text().to_string());
            }
        }
    }
    None
}

/// The names of the fields that a schema gives to `Query`. A schema with mistakes gives those that can be read.
fn query_fields(schema: &str) -> Vec<String> {
    let mut names = vec![];
    for definition in Parser::new(schema).parse().document().definitions() {
        let (type_name, fields) = match definition {
            Definition::ObjectTypeDefinition(object) => (object.name(), object.fields_definition()),
            Definition::ObjectTypeExtension(object) => (object.name(), object.fields_definition()),
            _ => continue,
        };
        let (Some(type_name), Some(fields)) = (type_name, fields) else { continue };
        if type_name.text() != "Query" {
            continue;
        }
        for field in fields.field_definitions() {
            if let Some(name) = field.name() {
                names.push(name.text().to_string());
            }
        }
    }
    names
}
