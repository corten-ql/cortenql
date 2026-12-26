//! Which fields the modules of a service have already.
use std::fs;
use std::path::Path;

use apollo_parser::cst::Definition;
use apollo_parser::Parser;

use crate::files::read;
use crate::Result;

/// Who has a field of `Query`: a schema file of the app or of a module, or CortenQL itself.
pub fn owner_of_query_field(app: &Path, field: &str) -> Result<Option<String>> {
    if matches!(field, "node" | "nodes") {
        return Ok(Some("CortenQL".to_owned()));
    }
    let mut folders = vec![app.join("schema")];
    if let Ok(modules) = fs::read_dir(app.join("modules")) {
        folders.extend(modules.flatten().map(|module| module.path().join("schema")));
    }
    while let Some(folder) = folders.pop() {
        for file in fs::read_dir(folder).into_iter().flatten().flatten() {
            // The files that CortenQL reads. A Mac can leave some that start with a dot and are not text.
            if file.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let file = file.path();
            if file.is_dir() {
                folders.push(file);
            } else if file.extension().is_some_and(|ending| ending == "graphqls" || ending == "graphql")
                && query_fields(&read(&file)?).iter().any(|name| name == field)
            {
                return Ok(Some(file.display().to_string()));
            }
        }
    }
    Ok(None)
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
