// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/resources/ClasspathResourceIndex.kt
use std::sync::Arc;

use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use crate::class_loader::{ClassLoader, Resource};

fn single(
    class_loader: &dyn ClassLoader,
    path: &str,
    what: &str,
) -> Result<Option<Resource>, Throwable> {
    let mut found = class_loader.get_resources(path).map_err(Throwable::from_error)?;
    if found.len() > 1 {
        return Err(not_exactly_one(&found, path, what));
    }
    Ok(found.pop())
}

fn not_exactly_one(found: &[Resource], path: &str, what: &str) -> Throwable {
    let mut urls: Vec<&str> = found.iter().map(|r| r.url.as_str()).collect();
    urls.sort_unstable();
    IllegalArgumentException::new(format!(
        "Expected exactly one {what} '{path}', found {}: [{}]",
        found.len(),
        urls.join(", ")
    ))
    .into()
}

/// The only resource at `path`. Fails if there is none or more than one.
pub fn require_resource_url(
    class_loader: &dyn ClassLoader,
    path: &str,
) -> Result<Resource, Throwable> {
    single(class_loader, path, "resource")?.ok_or_else(|| not_exactly_one(&[], path, "resource"))
}

/// A generated, sorted list of the resource paths an application may read.
#[derive(Clone)]
pub struct ClasspathResourceIndex {
    pub paths: Vec<String>,
    class_loader: Arc<dyn ClassLoader>,
}

impl ClasspathResourceIndex {
    pub fn resource_url(&self, path: &str) -> Result<Resource, Throwable> {
        if self.paths.binary_search_by(|p| p.as_str().cmp(path)).is_err() {
            return Err(IllegalArgumentException::new(format!(
                "Resource '{path}' is not present in this index"
            ))
            .into());
        }
        require_resource_url(&*self.class_loader, path)
    }

    /// `None` when the index itself is absent.
    pub fn load(
        index_resource_path: &str,
        class_loader: Arc<dyn ClassLoader>,
    ) -> Result<Option<Self>, Throwable> {
        let Some(index) = single(&*class_loader, index_resource_path, "resource index")? else {
            return Ok(None);
        };
        let paths: Vec<String> = index.read_text().lines().map(str::to_owned).collect();
        let reject = |problem: String| -> Result<Option<Self>, Throwable> {
            let message = format!("Resource index '{index_resource_path}' {problem}");
            Err(IllegalArgumentException::new(message).into())
        };
        if paths.iter().any(|p| p.trim().is_empty()) {
            return reject(format!("from '{}' must not contain blank entries", index.url));
        }
        if !paths.is_sorted() {
            return reject("must be sorted".to_owned());
        }
        let mut duplicates: Vec<&str> =
            paths.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0].as_str()).collect();
        duplicates.dedup();
        if !duplicates.is_empty() {
            return reject(format!("contains duplicate entries: {}", duplicates.join(", ")));
        }
        let invalid: Vec<&str> = paths
            .iter()
            .map(String::as_str)
            .filter(|p| {
                p.starts_with('/') || p.ends_with('/') || p.split('/').any(|c| c == "." || c == "..")
            })
            .collect();
        if !invalid.is_empty() {
            return reject(format!("contains invalid resource paths: {}", invalid.join(", ")));
        }
        Ok(Some(Self { paths, class_loader }))
    }
}
