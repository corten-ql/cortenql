//! Writes the files of a template.
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, Write};
use std::path::Path;

use crate::Result;

/// The text of a file.
pub fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()).into())
}

/// Writes a file, and its folder if it is not there.
pub fn write(path: &Path, text: &str) -> Result<()> {
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, text))
        .map_err(|error| format!("cannot write {}: {error}", path.display()).into())
}

/// Opens a file to change it, and gives its text too. Another `cortenql` that wants the same file waits until this one
/// is done with it.
pub fn open(path: &Path) -> Result<(File, String)> {
    lock_and_read(path).map_err(|error| format!("cannot change {}: {error}", path.display()).into())
}

fn lock_and_read(path: &Path) -> std::io::Result<(File, String)> {
    let mut file = File::options().read(true).write(true).open(path)?;
    match file.lock() {
        // Some network drives have no locks.
        Err(error) if error.kind() == ErrorKind::Unsupported => {}
        locked => locked?,
    }
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok((file, text))
}

/// Replaces the text of a file from [`open`]. Windows lets only the one who locked the file write to it.
pub fn replace(mut file: &File, path: &Path, text: &str) -> Result<()> {
    file.rewind()
        .and_then(|()| file.set_len(0))
        .and_then(|()| file.write_all(text.as_bytes()))
        .map_err(|error| format!("cannot write {}: {error}", path.display()).into())
}

/// Refuses a folder that is already there.
pub fn check_is_new(folder: &Path) -> Result<()> {
    // A link counts too, also one that leads nowhere.
    if folder.symlink_metadata().is_ok() {
        return Err(format!("{} is already there", folder.display()).into());
    }
    Ok(())
}

/// Creates a folder with these files, each a path in it and a text. If this fails, the folder is removed, so
/// [`check_is_new`] must have accepted it.
pub fn write_new(folder: &Path, files: &[(String, String)]) -> Result<()> {
    let written = files.iter().try_for_each(|(path, text)| write(&folder.join(path), text));
    if written.is_err() {
        let _ = fs::remove_dir_all(folder);
    }
    written
}

/// Puts the values in the place of `{{key}}`.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values.iter().fold(template.to_owned(), |text, (key, value)| text.replace(&format!("{{{{{key}}}}}"), value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_cannot_be_written_is_removed() {
        let parent = tempfile::tempdir().unwrap();
        let folder = parent.path().join("films");
        // The second file needs a folder where the first one is.
        let files = [("a".to_owned(), String::new()), ("a/b".to_owned(), String::new())];
        assert!(write_new(&folder, &files).unwrap_err().to_string().contains("cannot write"));
        assert!(!folder.exists());
    }
}
