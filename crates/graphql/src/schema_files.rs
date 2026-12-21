//! [`schema_files`]: the files of a `schema` folder.
use std::io;
use std::path::Path;

/// The files with SDL in `directory` and the folders below it, sorted by path. Each path is relative to
/// `directory` and has `/` between its parts on every system.
///
/// Files with SDL end with `.graphqls` or `.graphql`. Other files are left out, and so is everything whose name
/// starts with a dot. Fails if a folder cannot be read or a name is not UTF-8.
pub fn schema_files(directory: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    add_files(directory, "", &mut files)?;
    files.sort();
    Ok(files)
}

fn add_files(directory: &Path, prefix: &str, files: &mut Vec<String>) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str()).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, format!("the name of `{}` is not UTF-8", path.display()))
        })?;
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            add_files(&path, &format!("{prefix}{name}/"), files)?;
        } else if name.ends_with(".graphqls") || name.ends_with(".graphql") {
            files.push(format!("{prefix}{name}"));
        }
    }
    Ok(())
}
