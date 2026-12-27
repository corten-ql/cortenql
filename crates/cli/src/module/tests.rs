use std::path::PathBuf;

use tempfile::TempDir;

use super::*;
use crate::project;

/// A new service in a temporary folder.
fn service() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    project::create(folder.path(), "my-app", None).unwrap();
    let app = folder.path().join("my-app");
    (folder, app)
}
fn text(app: &Path, path: &str) -> String {
    fs::read_to_string(app.join(path)).unwrap()
}

#[test]
fn a_module_is_added_from_any_folder_of_the_service() {
    let (_folder, app) = service();
    add(&app, "films").unwrap();
    let message = add(&app.join("modules/films/src"), "user-accounts").unwrap();
    assert!(message.contains("{ userAccounts }"), "{message}");

    let manifest = text(&app, "Cargo.toml");
    assert!(manifest.contains("user-accounts = { path = \"modules/user-accounts\" }\n"), "{manifest}");
    let main = text(&app, "src/main.rs");
    assert!(
        main.contains("        user_accounts::module(),\n        films::module(),\n        greetings::module(),\n"),
        "{main}"
    );
    assert!(text(&app, "modules/user-accounts/schema/user-accounts.graphqls").contains("userAccounts: String!"));
    let lib = text(&app, "modules/user-accounts/src/lib.rs");
    assert!(lib.contains("async fn user_accounts(_: FieldContext<query::UserAccounts>)"), "{lib}");
}

#[test]
fn a_refused_module_changes_nothing() {
    let (folder, app) = service();
    fs::create_dir(app.join("modules/half")).unwrap();
    let more = "
[dev-dependencies]
tempfile = \"3\"
movies = { version = \"1\", package = \"films\" }
[target.'cfg(unix)'.dependencies]
rustix = \"1\"
";
    fs::write(app.join("Cargo.toml"), text(&app, "Cargo.toml") + more).unwrap();
    let before = (text(&app, "Cargo.toml"), text(&app, "src/main.rs"));
    for (name, reason) in [
        ("greetings", "already depends on"),
        ("serde-json", "already depends on"),
        ("my_app", "the app itself"),
        ("server", "hides a crate"),
        ("half", "already there"),
        ("Films", "cannot be a name"),
        ("films/../..", "cannot be a name"),
        ("type", "cannot be a name"),
        ("module", "cannot have the name"),
        ("greeting", "greetings.graphqls already has the field `greeting`"),
        ("nodes", "CortenQL already has"),
        ("tempfile", "already depends on"),
        ("rustix", "already depends on"),
        ("films", "already depends on"),
    ] {
        let error = add(&app, name).unwrap_err().to_string();
        assert!(error.contains(reason), "{name}: {error}");
    }
    assert_eq!(before, (text(&app, "Cargo.toml"), text(&app, "src/main.rs")));
    assert!(add(folder.path(), "films").unwrap_err().to_string().contains("no service here"));
}

#[test]
fn the_schema_files_are_those_that_cortenql_reads() {
    let (_folder, app) = service();
    let schema = app.join("modules/greetings/schema");
    fs::write(schema.join("._greetings.graphqls"), [0xff]).unwrap();
    fs::write(schema.join(".old.graphqls"), "extend type Query { films: Int }").unwrap();
    add(&app, "films").unwrap();
    fs::rename(schema.join("greetings.graphqls"), schema.join("greetings.graphql")).unwrap();
    let error = add(&app, "greeting").unwrap_err().to_string();
    assert!(error.contains("greetings.graphql already has the field"), "{error}");
}

#[test]
fn a_service_with_another_query_type_gets_no_module() {
    let (_folder, app) = service();
    let file = app.join("modules/greetings/schema/schema.graphqls");
    fs::write(&file, "schema { mutation: Change query: Root }").unwrap();
    let error = add(&app, "films").unwrap_err().to_string();
    assert!(error.contains("names the query type `Root`"), "{error}");
    assert!(!app.join("modules/films").exists());
    fs::write(&file, "schema { query: Query }").unwrap();
    add(&app, "films").unwrap();
}

#[test]
fn modules_that_are_added_at_the_same_time_are_all_there() {
    let (_folder, app) = service();
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    std::thread::scope(|scope| {
        for name in names {
            let app = &app;
            scope.spawn(move || add(app, name).unwrap());
        }
    });
    for name in names {
        assert!(text(&app, "Cargo.toml").contains(&format!("modules/{name}\"")), "{name}");
        assert!(text(&app, "src/main.rs").contains(&format!(" {name}::module(),")), "{name}");
    }
}

#[test]
fn a_manifest_keeps_its_line_endings() {
    let (_folder, app) = service();
    fs::write(app.join("Cargo.toml"), text(&app, "Cargo.toml").replace('\n', "\r\n")).unwrap();
    add(&app, "films").unwrap();
    assert!(!text(&app, "Cargo.toml").replace("\r\n", "").contains('\n'));
}

#[test]
fn a_service_can_be_a_part_of_a_workspace() {
    let (folder, app) = service();
    let manifest = text(&app, "Cargo.toml");
    let (package, rest) = manifest.split_once("[workspace]").unwrap();
    let dependencies = rest.split_once("[dependencies]").unwrap().1;
    fs::write(app.join("Cargo.toml"), format!("{package}[dependencies]{dependencies}")).unwrap();
    let root = folder.path().join("Cargo.toml");
    assert!(add(&app, "films").unwrap_err().to_string().contains("my-app"));
    fs::write(&root, "[workspace]\nmembers = [\"my-app\"]\n").unwrap();
    let error = add(&app, "films").unwrap_err().to_string();
    assert!(error.contains(&root.display().to_string()), "{error}");
    fs::write(&root, "[workspace]\nmembers = [\"my-app\"]\n[workspace.dependencies]\ncortenql = \"0.1\"\n").unwrap();
    add(&app, "films").unwrap();
}

#[test]
fn another_package_of_the_workspace_keeps_its_name() {
    let (_folder, app) = service();
    let other = app.join("modules/films-src");
    fs::create_dir_all(other.join("src")).unwrap();
    fs::write(other.join("src/lib.rs"), "").unwrap();
    fs::write(other.join("Cargo.toml"), "[package]\nname = \"films\"\nversion = \"0.1.0\"").unwrap();
    let error = add(&app, "films").unwrap_err().to_string();
    assert!(error.contains("already has a package with the name films") && error.contains("films-src"), "{error}");
    add(&app, "books").unwrap();
}

#[test]
fn a_module_that_is_a_program_is_not_the_service() {
    let (_folder, app) = service();
    fs::write(app.join("modules/greetings/src/main.rs"), "fn main() {}").unwrap();
    add(&app.join("modules/greetings/src"), "films").unwrap();
    assert!(text(&app, "Cargo.toml").contains("films"));
}

#[test]
fn a_name_that_the_app_uses_is_refused() {
    for (code, is_added) in [
        ("mod films { pub fn module() {} }", false),
        ("use std::{fs as films, io};", false),
        ("use shop::films;", false),
        ("extern crate std as films;", false),
        ("mod tests { mod films {} }\nuse shop::films::*;", true),
    ] {
        let (_folder, app) = service();
        let main = text(&app, "src/main.rs") + code;
        fs::write(app.join("src/main.rs"), &main).unwrap();
        let added = add(&app, "films");
        assert_eq!(is_added, added.is_ok(), "{code}");
        if let Err(error) = added {
            assert!(error.to_string().contains("which hides the crate"), "{error}");
            assert_eq!(main, text(&app, "src/main.rs"));
        }
    }
}

#[test]
fn compose_can_be_written_in_several_ways() {
    for (source, expected) in [
        ("compose([])", Some("compose([films::module()])")),
        ("compose([a::module()?])", Some("compose([films::module(), a::module()?])")),
        ("cortenql::compose(\n[a])", Some("cortenql::compose(\n[films::module(), a])")),
        ("compose([\n    a, // [a]\n])", Some("compose([\n    films::module(),\n    a, // [a]\n])")),
        ("compose([ \r\n    a,\r\n])", Some("compose([ \r\n    films::module(), \r\n    a,\r\n])")),
        ("/* é compose([]) */ compose([a])", Some("/* é compose([]) */ compose([films::module(), a])")),
        ("println!(\"compose([])\"); compose([a])", Some("println!(\"compose([])\"); compose([films::module(), a])")),
        ("decompose([a])", None),
        ("compose(modules)", None),
        ("compose([", None),
        ("compose([a]); compose([a, b])", None),
        ("compose([a]); compose(modules)", None),
    ] {
        let in_function = |code: &str| format!("fn main() {{ {code}; }}");
        assert_eq!(expected.map(in_function), add_to_compose(&in_function(source), "films"), "{source}");
    }
    let with_test = |modules| {
        format!("#[cfg(test)]\nmod tests {{ fn f() {{ compose([a]); }} }}\nfn main() {{ compose([{modules}]); }}")
    };
    assert_eq!(Some(with_test("films::module(), a")), add_to_compose(&with_test("a"), "films"));
}

#[cfg(unix)]
#[test]
fn links_in_a_circle_are_not_followed_forever() {
    let (_folder, app) = service();
    let schema = app.join("modules/greetings/schema");
    for link in ["up", "up2"] {
        std::os::unix::fs::symlink(&schema, schema.join(link)).unwrap();
    }
    add(&app, "films").unwrap();
}
