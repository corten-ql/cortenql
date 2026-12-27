//! Which fields the modules of a service have already.
use std::collections::HashSet;
use std::fs;
use std::path::Path;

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
    let mut folders = vec![app.join("schema")];
    if let Ok(modules) = fs::read_dir(app.join("modules")) {
        folders.extend(modules.flatten().map(|module| module.path().join("schema")));
    }
    let mut owner = None;
    // A folder can have a link to one that it is in itself, and following that would never end.
    let mut seen = HashSet::new();
    while let Some(folder) = folders.pop() {
        if !folder.canonicalize().is_ok_and(|real_path| seen.insert(real_path)) {
            continue;
        }
        for file in fs::read_dir(folder).into_iter().flatten().flatten() {
            // The files that CortenQL reads. A Mac can leave some that start with a dot and are not text.
            if file.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let file = file.path();
            if file.is_dir() {
                folders.push(file);
            } else if file.extension().is_some_and(|ending| ending == "graphqls" || ending == "graphql") {
                let schema = read(&file)?;
                let file = file.display();
                if let Some(other) = query_type(&schema).filter(|name| name != "Query") {
                    return Err(format!("{file} names the query type `{other}`, and a new module needs `Query`").into());
                }
                if owner.is_none() && query_fields(&schema).iter().any(|name| name == field) {
                    owner = Some(file.to_string());
                }
            }
        }
    }
    Ok(owner)
}

/// The query type that a schema names in `schema { query: Root }`.
fn query_type(schema: &str) -> Option<String> {
    let definitions = Parser::new(schema).parse().document().definitions();
    let operations = definitions.flat_map(|definition| match definition {
        Definition::SchemaDefinition(schema) => schema.root_operation_type_definitions().collect(),
        Definition::SchemaExtension(schema) => schema.root_operation_type_definitions().collect(),
        _ => Vec::new(),
    });
    let mut queries = operations.filter(|root| root.operation_type().is_some_and(|kind| kind.query_token().is_some()));
    Some(queries.next()?.named_type()?.name()?.text().to_string())
}

/// The names of the fields that a schema gives to `Query`. A schema with mistakes gives those that can be read.
fn query_fields(schema: &str) -> Vec<String> {
    let document = Parser::new(schema).parse().document();
    let fields = document.definitions().filter_map(|definition| {
        let (name, fields) = match definition {
            Definition::ObjectTypeDefinition(object) => (object.name(), object.fields_definition()),
            Definition::ObjectTypeExtension(object) => (object.name(), object.fields_definition()),
            _ => return None,
        };
        fields.filter(|_| name.is_some_and(|name| name.text() == "Query"))
    });
    fields
        .flat_map(|fields| fields.field_definitions())
        .filter_map(|field| Some(field.name()?.text().to_string()))
        .collect()
}
