use std::fmt;
use std::fs::File;
use std::io::{self, Cursor, Read};
use std::path::PathBuf;
use std::sync::Arc;

use vd_shared_utils::class_loader::Resource;

type Open = dyn Fn() -> io::Result<Box<dyn Read + Send>> + Send + Sync;

/// Content that can be opened repeatedly, with a description for error messages.
#[derive(Clone)]
pub struct InputStreamSource {
    open: Arc<Open>,
    description: Arc<str>,
}
impl InputStreamSource {
    pub fn new<R: Read + Send + 'static>(
        description: impl Into<Arc<str>>,
        open: impl Fn() -> io::Result<R> + Send + Sync + 'static,
    ) -> Self {
        let open = move || open().map(|reader| Box::new(reader) as Box<dyn Read + Send>);
        Self { open: Arc::new(open), description: description.into() }
    }
    /// Kotlin: `fromUrl`. URLs are only used for resources found by a class loader.
    pub fn from_resource(resource: Resource) -> Self {
        let description = format!("InputStreamSource from URL '{}'", resource.url);
        Self::new(description, move || Ok(Cursor::new(resource.content.clone())))
    }
    pub fn from_file(file: impl Into<PathBuf>) -> Self {
        let file = file.into();
        let description = format!("InputStreamSource from file '{}'", file.display());
        Self::new(description, move || File::open(&file))
    }
    /// The name identifies this content in the description.
    pub fn from_string(content: impl Into<String>, name: &str) -> Self {
        let content: Arc<[u8]> = content.into().into_bytes().into();
        let description = format!("InputStreamSource from string named '{name}'");
        Self::new(description, move || Ok(Cursor::new(content.clone())))
    }
    pub fn open_stream(&self) -> io::Result<Box<dyn Read + Send>> {
        (self.open)()
    }
}
impl fmt::Display for InputStreamSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.description)
    }
}
impl fmt::Debug for InputStreamSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.description)
    }
}
