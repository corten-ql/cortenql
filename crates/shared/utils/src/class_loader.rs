//! What Viaduct uses of `java.lang.ClassLoader`: finding resources by path across several
//! roots. Not an upstream file.
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    /// Identifies the resource in diagnostics.
    pub url: String,
    pub content: Arc<[u8]>,
}
impl Resource {
    /// Decodes like a JVM reader: malformed UTF-8 is replaced, not rejected.
    pub fn read_text(&self) -> String {
        String::from_utf8_lossy(&self.content).into_owned()
    }
}

pub trait ClassLoader: Send + Sync {
    /// Every resource at exactly this path, in root order.
    fn get_resources(&self, path: &str) -> io::Result<Vec<Resource>>;
}

/// Looks resources up below a list of directories.
#[derive(Debug, Clone)]
pub struct DirectoryClassLoader {
    roots: Vec<PathBuf>,
}
impl DirectoryClassLoader {
    pub fn new(roots: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        Self { roots: roots.into_iter().map(Into::into).collect() }
    }
}
impl ClassLoader for DirectoryClassLoader {
    fn get_resources(&self, path: &str) -> io::Result<Vec<Resource>> {
        // Never leave the root.
        if !Path::new(path).components().all(|c| matches!(c, Component::Normal(_))) {
            return Ok(Vec::new());
        }
        let mut found = Vec::new();
        for root in &self.roots {
            let file = root.join(path);
            if file.is_file() {
                let content = std::fs::read(&file)?.into();
                found.push(Resource { url: format!("file:{}", file.display()), content });
            }
        }
        Ok(found)
    }
}

/// Serves resources held in memory, such as those compiled in with `include_bytes!`.
#[derive(Debug, Clone, Default)]
pub struct EmbeddedClassLoader {
    entries: Vec<(String, Arc<[u8]>)>,
}
impl EmbeddedClassLoader {
    pub fn new() -> Self {
        Self::default()
    }
    /// Adding a path twice models two archives that both contain it.
    pub fn add(&mut self, path: impl Into<String>, content: &[u8]) -> &mut Self {
        self.entries.push((path.into(), content.into()));
        self
    }
}
impl ClassLoader for EmbeddedClassLoader {
    fn get_resources(&self, path: &str) -> io::Result<Vec<Resource>> {
        let matching = self.entries.iter().enumerate().filter(|(_, (p, _))| p == path);
        Ok(matching
            .map(|(i, (p, content))| Resource {
                url: format!("embedded:{i}!/{p}"),
                content: content.clone(),
            })
            .collect())
    }
}
