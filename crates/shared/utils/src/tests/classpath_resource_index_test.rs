// Ported from core/shared/utils/src/test/kotlin/viaduct/utils/resources/ClasspathResourceIndexTest.kt
use std::sync::Arc;

use crate::class_loader::{ClassLoader, DirectoryClassLoader, EmbeddedClassLoader};
use crate::classpath_resource_index::{require_resource_url, ClasspathResourceIndex};

const INDEX: &str = "META-INF/test.index";

fn loader(entries: &[(&str, &str)]) -> Arc<EmbeddedClassLoader> {
    let mut l = EmbeddedClassLoader::new();
    for (path, content) in entries {
        l.add(*path, content.as_bytes());
    }
    Arc::new(l)
}
#[track_caller]
fn load_error(entries: &[(&str, &str)], expected: &str) {
    let Err(e) = ClasspathResourceIndex::load(INDEX, loader(entries)) else {
        panic!("expected an error containing {expected:?}")
    };
    assert!(e.to_string().contains(expected), "{e}");
}

#[test]
fn loads_sorted_exact_resource_paths() {
    let l = loader(&[
        (INDEX, "resources/a.txt\nresources/b.txt\n"),
        ("resources/a.txt", "alpha"),
        ("resources/b.txt", "beta"),
    ]);
    let index = ClasspathResourceIndex::load(INDEX, l).unwrap().unwrap();
    assert_eq!(vec!["resources/a.txt", "resources/b.txt"], index.paths);
    assert_eq!("beta", index.resource_url("resources/b.txt").unwrap().read_text());
}

#[test]
fn returns_none_when_the_index_is_absent_and_accepts_an_empty_index() {
    assert!(ClasspathResourceIndex::load(INDEX, loader(&[])).unwrap().is_none());
    let index = ClasspathResourceIndex::load(INDEX, loader(&[(INDEX, "")])).unwrap().unwrap();
    assert!(index.paths.is_empty());
}

#[test]
fn rejects_malformed_indexes() {
    load_error(&[(INDEX, "a\n"), (INDEX, "a\n")], "Expected exactly one resource index");
    load_error(&[(INDEX, "b\na\n")], "must be sorted");
    load_error(&[(INDEX, "a\na\nb\n")], "contains duplicate entries: a");
    load_error(&[(INDEX, "\na\n")], "must not contain blank entries");
    for path in ["/resources/a.txt", "resources/../a.txt", "resources/./a.txt", "resources/"] {
        load_error(&[(INDEX, path)], "invalid resource paths");
    }
}

#[test]
fn an_indexed_resource_must_exist_exactly_once() {
    let l = loader(&[(INDEX, "a\nb\n"), ("b", "1"), ("b", "2"), ("unlisted", "")]);
    let index = ClasspathResourceIndex::load(INDEX, l).unwrap().unwrap();
    for (path, expected) in [("a", "found 0"), ("b", "found 2"), ("unlisted", "not present in this index")] {
        let e = index.resource_url(path).unwrap_err().to_string();
        assert!(e.contains(expected), "{e}");
    }
}

#[test]
fn directories_are_searched_without_leaving_their_root() {
    let temp = std::env::temp_dir().join(format!("vd-utils-{}", std::process::id()));
    let root = temp.join("root");
    std::fs::create_dir_all(root.join("resources")).unwrap();
    std::fs::write(root.join("resources/a.txt"), "alpha").unwrap();
    std::fs::write(temp.join("outside.txt"), "secret").unwrap();
    let l = DirectoryClassLoader::new([&root]);
    assert_eq!("alpha", require_resource_url(&l, "resources/a.txt").unwrap().read_text());
    assert!(l.get_resources("../outside.txt").unwrap().is_empty());
    assert!(l.get_resources("resources").unwrap().is_empty());
    std::fs::remove_dir_all(&temp).unwrap();
}
