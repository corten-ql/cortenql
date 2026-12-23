//! Writes the files of a template.
use std::fs;
use std::path::Path;

use crate::Result;

/// Creates a folder with these files, each a path in it and a text. The folder must not be there yet.
pub fn write_new(folder: &Path, files: &[(String, String)]) -> Result<()> {
    if folder.exists() {
        return Err(format!("{} is already there", folder.display()).into());
    }
    for (path, text) in files {
        let path = folder.join(path);
        fs::create_dir_all(path.parent().unwrap_or(folder))?;
        fs::write(&path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    Ok(())
}

/// Puts the values in the place of `{{key}}`.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(template.to_owned(), |text, (key, value)| text.replace(&format!("{{{{{key}}}}}"), value))
}
