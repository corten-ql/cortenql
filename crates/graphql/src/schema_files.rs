//! [`schema_files`]: the files of a `schema` folder.
use std::io;
use std::path::{Path, PathBuf};

/// The files with SDL in `directory` and the folders below it, sorted by path. Each path is relative to
/// `directory` and has `/` between its parts on every system.
///
/// Files with SDL end with `.graphqls` or `.graphql`. Other files are left out, and so is everything whose name
/// starts with a dot. A link to a folder that it is in itself is left out too. Fails if a folder cannot be read or a name is not UTF-8.
pub fn schema_files(directory: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    add_files(directory, "", &mut vec![directory.canonicalize()?], &mut files)?;
    files.sort();
    Ok(files)
}

/// `parents` are the real paths of the folder and of those above it. Without them, links in a circle would never end.
fn add_files(directory: &Path, prefix: &str, parents: &mut Vec<PathBuf>, files: &mut Vec<String>) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str()).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, format!("the name of `{}` is not UTF-8", path.display()))
        })?;
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            let real_path = path.canonicalize()?;
            if !parents.contains(&real_path) {
                parents.push(real_path);
                add_files(&path, &format!("{prefix}{name}/"), parents, files)?;
                parents.pop();
            }
        } else if name.ends_with(".graphqls") || name.ends_with(".graphql") {
            files.push(format!("{prefix}{name}"));
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn links_in_a_circle_are_left_out() {
        let directory = std::env::temp_dir().join(format!("cortenql-schema-files-{}", std::process::id()));
        std::fs::create_dir_all(directory.join("a")).unwrap();
        std::fs::write(directory.join("a/film.graphqls"), "").unwrap();
        for link in ["a/up", "a/up2"] {
            std::os::unix::fs::symlink(&directory, directory.join(link)).unwrap();
        }
        std::os::unix::fs::symlink(directory.join("a"), directory.join("b")).unwrap();
        assert_eq!(schema_files(&directory).unwrap(), ["a/film.graphqls", "b/film.graphqls"]);
        std::fs::remove_dir_all(&directory).unwrap();
    }
}
