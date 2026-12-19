use std::path::Path;

use crate::{generate_from_files, generate_from_sdl};

fn generate(sdl: &str) -> String {
    generate_from_sdl(sdl).unwrap()
}
fn error(sdl: &str) -> String {
    (*generate_from_sdl(sdl).unwrap_err()).to_string()
}

/// The tests of the other tenant crates use this code. Set `UPDATE_GENERATED` to replace it.
#[test]
fn the_code_for_the_tests_is_up_to_date() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
    for name in ["starwars", "contracts"] {
        let schema = directory.join(format!("{name}.graphqls"));
        let file = directory.join(format!("{name}.rs"));
        let output = std::env::temp_dir().join(format!("viaduct-codegen-{}.rs", std::process::id()));
        generate_from_files(&[schema], &output).unwrap();
        // The tenant crates cannot depend on `viaduct`, so their copy names the API crate itself.
        let code =
            std::fs::read_to_string(&output).unwrap().replace("::viaduct::tenant_api::", "::viaduct_tenant_api::");
        std::fs::remove_file(&output).unwrap();
        if std::env::var_os("UPDATE_GENERATED").is_some() {
            std::fs::write(&file, &code).unwrap();
        }
        let current = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(current == code, "run the test with UPDATE_GENERATED=1 to update the code for {name}");
    }
}

#[test]
fn types_with_names_of_the_standard_library_do_not_hide_it() {
    let code = generate("extend type Query { option: Option vec: [Int] } type Option { string: String }");
    let result = "-> ::viaduct_tenant_api::Result<::std::option::Option";
    assert!(code.contains(&format!("pub fn string(&self) {result}<::std::string::String>>")));
    assert!(code.contains(&format!("pub fn vec(&self) {result}<::std::vec::Vec<")));
    let code = generate("extend type Query { a: [String] }");
    assert!(code.contains("pub fn a(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<String>>>>"));
}

#[test]
fn types_whose_rust_names_are_the_same_get_different_ones() {
    let code = generate(
        "extend type Query { a: Film_Set b: FilmSet c: FilmSetBuilder }
        type Film_Set { a: Int } type FilmSet { a: Int } type FilmSetBuilder { a: Int }",
    );
    for declaration in [
        "pub struct FilmSet = \"Film_Set\", FilmSetBuilder_;",
        "pub struct FilmSet_ = \"FilmSet\", FilmSet_Builder;",
        "pub struct FilmSetBuilder = \"FilmSetBuilder\", FilmSetBuilderBuilder;",
    ] {
        assert!(code.contains(declaration), "{declaration}");
    }
}

#[test]
fn code_in_descriptions_is_not_a_test() {
    let code = generate("extend type Query { \"\"\"\nExample:\n```\na\n```\n\"\"\" a: Int }");
    assert!(code.contains("    /// Example:\n    /// ```text\n    /// a\n    /// ```\n    ///\n    /// `None` if"));
}

#[test]
fn mutations_can_neither_be_batched_nor_selective() {
    let expected = "@resolver(isBatching: true) is not supported on mutation field Mutation.a";
    let batched = "extend type Query { a: Int } extend type Mutation { a: Int @resolver(isBatching: true) }";
    assert_eq!(expected, error(batched));
    let namespace = "extend type Query { a: Int } extend type Mutation { films: Films }
        type Films @namespaceType { a: Film @resolver(isSelective: true) } type Film { a: Int }";
    assert_eq!("@resolver(isSelective: true) is not supported on mutation field Films.a", error(namespace));
}

#[test]
fn id_of_needs_a_node_type() {
    let expected = "@idOf(type: \"Nothing\") references undefined type `Nothing`";
    assert_eq!(expected, error("extend type Query { a: ID @idOf(type: \"Nothing\") }"));
    let expected = "@idOf(type: \"Film\") references type `Film` which does not implement Node.";
    assert_eq!(expected, error("extend type Query { a(id: ID @idOf(type: \"Film\")): Film } type Film { a: Int }"));
}

#[test]
fn backing_data_needs_the_rust_type() {
    let expected = "Backing data field a must have @backingData directive defined in schema.";
    assert_eq!(expected, error("extend type Query { a: BackingData }"));
}

#[test]
fn a_connection_without_arguments_for_pages_has_ordinary_arguments() {
    let connection = "type FilmConnection @connection { edges: [FilmEdge] pageInfo: PageInfo! }
        type FilmEdge @edge { node: Film cursor: String! } type Film { a: Int }";
    let code =
        |arguments: &str| generate(&format!("extend type Query {{ films{arguments}: FilmConnection }} {connection}"));
    assert!(!code("(a: Int)").contains("ConnectionArguments for"));
    assert!(code("(first: Int!, a: Int)")
        .contains("Paging::Forward {\n            first: Some(self.first()?),\n            after: None,\n        })"));
    assert!(code("(before: String)")
        .contains("Paging::Backward {\n            last: None,\n            before: self.before()?,"));
}
