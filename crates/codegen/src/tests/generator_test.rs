use std::path::Path;

use cortenql_graphql::default_schema_factory::{add_defaults, AddDefaults};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::type_definition_registry::TypeDefinitionRegistry;

use crate::{generate_for_module, generate_from_files, generate_from_sdl, generate_from_sources};

fn generate(sdl: &str) -> String {
    generate_from_sdl(sdl).unwrap()
}
fn error(sdl: &str) -> String {
    generate_from_sdl(sdl).unwrap_err().to_string()
}

/// The tests of `cortenql_module` use this code. Set `UPDATE_GENERATED` to replace it.
#[test]
fn the_code_for_the_tests_is_up_to_date() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
    for name in ["starwars", "contracts"] {
        let schema = directory.join(format!("{name}.graphqls"));
        let file = directory.join(format!("{name}.rs"));
        // `cortenql_module` cannot depend on `cortenql`, so its copy names that crate itself.
        let mut registry = TypeDefinitionRegistry::parse_files(&[schema]).unwrap();
        add_defaults(&mut registry, AddDefaults::default()).unwrap();
        let code = crate::generate(&GraphQLSchema::make_unexecutable_schema(registry).unwrap()).unwrap();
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
    let result = "-> ::cortenql_module::api::Result<::std::option::Option";
    assert!(code.contains(&format!("pub fn string(&self) {result}<::std::string::String>>")));
    assert!(code.contains(&format!("pub fn vec(&self) {result}<::std::vec::Vec<")));
}

#[test]
fn types_whose_rust_names_are_the_same_get_different_ones() {
    let code = generate(
        "extend type Query { a: Film_Set b: FilmSet c: FilmSetBuilder }
        type Film_Set { a: Int } type FilmSet { a: Int } type FilmSetBuilder { a: Int }",
    );
    for declaration in [
        "pub struct FilmSet = \"FilmSet\", FilmSetBuilder_;",
        "pub struct FilmSet_ = \"Film_Set\", FilmSet_Builder;",
        "pub struct FilmSetBuilder = \"FilmSetBuilder\", FilmSetBuilderBuilder;",
    ] {
        assert!(code.contains(declaration), "{declaration}");
    }
}

#[test]
fn the_order_of_the_schema_does_not_decide_who_gets_a_name() {
    let fields = ["fooBar(a: Int): Int @resolver", "foo_bar(b: Int): Int @resolver", "film: Int", "tryFilm: Int"];
    let types = ["type Film_Set { a: Int }", "type FilmSet { a: Int }", "enum E { NEW_HOPE NewHope }"];
    let lines = |fields: &[&str], types: &[&str]| {
        let code = generate(&format!("extend type Query {{ {} }} {}", fields.join(" "), types.join(" ")));
        let mut lines: Vec<_> = code.lines().map(str::to_owned).collect();
        lines.sort();
        (code, lines)
    };
    let (code, sorted) = lines(&fields, &types);
    let (_, reversed) = lines(&fields.iter().rev().copied().collect::<Vec<_>>(), &types);
    assert_eq!(sorted, reversed);
    let (_, reversed) = lines(&fields, &types.iter().rev().copied().collect::<Vec<_>>());
    assert_eq!(sorted, reversed);
    // The types for the arguments of fields of different types can want the same name too.
    let types = ["type Film { setTitle(a: Int): Int @resolver }", "type FilmSet { title(b: Int): Int @resolver }"];
    let (arguments, sorted) = lines(&["film: Film"], &types);
    assert_eq!(sorted, lines(&["film: Film"], &[types[1], types[0]]).1);
    assert!(arguments.contains("pub struct FilmSetTitleArguments = \"Film_SetTitle_Arguments\""), "{arguments}");
    assert!(arguments.contains("pub struct FilmSetTitleArguments_ = \"FilmSet_Title_Arguments\""), "{arguments}");
    // A name that is the same in Rust stays as it is.
    let getter = |function: &str, field: &str| {
        code.contains(&format!("{function}(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {{\n        self.0.read(\"{field}\", "))
    };
    assert!(getter("fn foo_bar", "foo_bar") && getter("fn foo_bar_", "fooBar"), "{code}");
    assert!(getter("fn try_film", "tryFilm") && code.contains("fn try_film_("), "{code}");
}

#[test]
fn a_field_does_not_hide_a_function_of_its_type() {
    let code = generate("extend type Query { get(isPresent: Int): Int @resolver fromList: Int objectBuilder: Int }");
    for function in ["get_", "is_present_", "from_list_", "object_builder_"] {
        assert!(code.contains(&format!("pub fn {function}(")), "{function} {code}");
    }
    assert!(code.contains("self.0.read(\"get\", "), "{code}");
}

/// The attributes for lines of a description.
fn docs(indent: &str, lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{indent}#[cfg_attr(not(doctest), doc = {line:?})]\n")).collect()
}

#[test]
fn code_in_descriptions_is_not_a_test() {
    let code = generate("extend type Query { \"\"\"\nExample:\n```\na\n```\n\"\"\" a: Int }");
    let expected = docs("    ", &["Example:", "```text", "a", "```"]) + "    ///\n    /// `None` if";
    assert!(code.contains(&expected), "{code}");
}

#[test]
fn only_code_in_another_language_keeps_it() {
    for (description, expected) in [
        ("~~~\na\n```\n~~~\nb", "~~~text|a|```|~~~|b"),
        ("````\n```\na\n```\n````\n```\nb\n```", "````text|```|a|```|````|```text|b|```"),
        ("> ```\n> a\n> ```\n- ```\n  b\n  ```", "> ```text|> a|> ```|- ```text|b|```"),
        ("```rust\na\n```\n```graphql\nb\n```\n```c``` d", "```rust|a|```|```graphql|b|```|```c``` d"),
        ("```no_run\na\n```\n```edition2021\nb\n```", "```no_run|a|```|```edition2021|b|```"),
    ] {
        let code = generate(&format!("extend type Query {{ \"\"\"\n{description}\n\"\"\" a: Int }}"));
        let expected = docs("    ", &expected.split('|').collect::<Vec<_>>());
        assert!(code.contains(&expected), "{expected}{code}");
    }
}

#[test]
fn descriptions_have_no_characters_that_rust_refuses() {
    let code = generate(r#"extend type Query { "a\rb\r\nc \u202Ed\u2069" a: Int }"#);
    assert!(code.contains(&docs("    ", &["a", "b", "c d"])), "{code}");
}

#[test]
fn mutations_can_neither_be_batched_nor_selective() {
    let expected =
        "schema.graphqls:Mutation.a: @resolver(isBatching: true) is not supported on mutation field Mutation.a";
    let batched = "extend type Query { a: Int } extend type Mutation { a: Int @resolver(isBatching: true) }";
    assert_eq!(expected, error(batched));
    let namespace = "extend type Query { a: Int } extend type Mutation { films: Films }
        type Films @namespaceType { a: Film @resolver(isSelective: true) } type Film { a: Int }";
    assert_eq!(
        "schema.graphqls:Films.a: @resolver(isSelective: true) is not supported on mutation field Films.a",
        error(namespace)
    );
}

#[test]
fn a_field_of_a_namespace_in_the_mutation_type_is_a_mutation() {
    let code = generate(
        "extend type Query { a: Int } extend type Mutation { films: Films }
        type Films @namespaceType { publish: Int @resolver }",
    );
    assert!(code.contains("MutationField for films::Publish"), "{code}");
    assert!(!code.contains("HasObjectValue"), "{code}");
}

#[test]
fn subscriptions_have_a_kind_of_resolver_of_their_own() {
    let sdl = "extend type Query { a: Int } extend type Subscription { a: Film @resolver } type Film { a: Int }";
    let code = generate(sdl);
    assert!(code.contains("SubscriptionField for subscription::A"), "{code}");
    assert!(!code.contains("UnbatchedField") && !code.contains("HasObjectValue"), "{code}");
    for option in ["isBatching", "isSelective"] {
        let expected = format!(
            "schema.graphqls:Subscription.a: @resolver({option}: true) is not supported on subscription field Subscription.a"
        );
        assert_eq!(expected, error(&sdl.replace("@resolver", &format!("@resolver({option}: true)"))));
    }
}

#[test]
fn id_of_needs_a_node_type() {
    let expected = "schema.graphqls:Query.a: @idOf(type: \"Nothing\") references undefined type `Nothing`";
    assert_eq!(expected, error("extend type Query { a: ID @idOf(type: \"Nothing\") }"));
    let expected = "schema.graphqls:Query.a.id: @idOf(type: \"Film\") references non-Node type `Film`";
    assert_eq!(
        expected,
        error("extend type Query { a(id: ID @idOf(type: \"Film\")): Film @resolver } type Film { a: Int }")
    );
}

#[test]
fn backing_data_needs_the_rust_type() {
    let error = error("extend type Query { a: BackingData }");
    assert!(error.starts_with("schema.graphqls:Query.a: Missing @backingData directive."), "{error}");
}

#[test]
fn types_do_not_hide_the_names_that_other_code_needs() {
    let code = generate(
        r#"type Vec { a: BackingData @backingData(class: "Vec<my::Vec, Option<Box<u8>>>") } type Box { a: Int }
        extend type Query { a: Cortenql b: Std } type Cortenql { a: Int } type Std { a: Int }"#,
    );
    let class = "BackingData<::std::vec::Vec<my::Vec, ::std::option::Option<::std::boxed::Box<u8>>>>";
    assert!(code.contains(class), "{code}");
    assert!(code.contains("pub mod cortenql_ {") && code.contains("pub mod std_ {"), "{code}");
}

#[test]
fn an_argument_does_not_hide_a_function_for_pages() {
    let names = "validate: Int, paging: Int, checkPageSize: Int, toOffsetLimit: Int, toOffsetLimitWithTotal: Int, \
                 requiresTotalCountForOffsetLimit: Int";
    let code = generate(&format!(
        "extend type Query {{ films(first: Int, {names}): FilmConnection @resolver other({names}): Int @resolver }}
        type FilmConnection @connection {{ edges: [FilmEdge] pageInfo: PageInfo! }}
        type FilmEdge @edge {{ node: Int cursor: String! }}"
    ));
    let getters = |arguments: &str| {
        let own = code.split(&format!("impl {arguments} {{")).nth(1).unwrap().split("\n}").next().unwrap();
        own.lines().filter_map(|line| line.trim().strip_prefix("pub fn ")?.split('(').next()).collect::<Vec<_>>()
    };
    let functions = [
        "validate",
        "paging",
        "check_page_size",
        "to_offset_limit",
        "to_offset_limit_with_total",
        "requires_total_count_for_offset_limit",
    ];
    assert_eq!(functions.map(|name| format!("{name}_")), getters("QueryFilmsArguments")[1..]);
    // The arguments of other fields do not have these functions.
    assert_eq!(functions, getters("QueryOtherArguments")[..]);
}

#[test]
fn a_connection_without_arguments_for_pages_has_ordinary_arguments() {
    let connection = "type FilmConnection @connection { edges: [FilmEdge] pageInfo: PageInfo! }
        type FilmEdge @edge { node: Film cursor: String! } type Film { a: Int }";
    let code = |arguments: &str| {
        generate(&format!("extend type Query {{ films{arguments}: FilmConnection @resolver }} {connection}"))
    };
    assert!(!code("(a: Int)").contains("ConnectionArguments for"));
    assert!(code("(first: Int, a: Int)")
        .contains("Paging::Forward {\n            first: self.first()?,\n            after: ::std::option::Option::None,\n        })"));
    assert!(code("(before: String)").contains(
        "Paging::Backward {\n            last: ::std::option::Option::None,\n            before: self.before()?,"
    ));
}

#[test]
fn services_get_the_path_of_the_facade_and_texts_of_the_schema_stay_as_they_are() {
    let sdl = r#"extend type Query {
        "Not ::cortenql_module::api::scalars but a text"
        cast: BackingData @backingData(class: "crate::cortenql_module::api::Cast")
    }"#;
    let code = generate_from_sources(&[("query.graphqls", sdl)]).unwrap();
    assert!(code.contains("doc = \"Not ::cortenql_module::api::scalars but a text\""), "{code}");
    assert!(
        code.contains("::cortenql::module::api::scalars::BackingData<crate::cortenql_module::api::Cast>"),
        "{code}"
    );
    let from_the_schema =
        code.matches("Not ::cortenql_module").count() + code.matches("crate::cortenql_module").count();
    assert_eq!(from_the_schema, code.matches("cortenql_module").count());
    assert!(!generate(sdl).contains("::cortenql::"));
}

#[test]
fn files_for_a_build_script_refer_to_the_facade() {
    let directory = std::env::temp_dir().join(format!("cortenql-codegen-files-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let (schema, output) = (directory.join("schema.graphqls"), directory.join("schema.rs"));
    std::fs::write(&schema, "extend type Query { a: Int }").unwrap();
    generate_from_files(&[&schema], &output).unwrap();
    let code = std::fs::read_to_string(&output).unwrap();
    std::fs::remove_dir_all(&directory).unwrap();
    assert!(code.contains("::cortenql::module::api::graphql_object!") && !code.contains("cortenql_module"));
}

#[test]
fn problems_name_the_file_and_several_files_make_one_schema() {
    let first = "extend type Query { film: Film }\n# ends with a comment";
    let code = generate_from_sources(&[("a.graphqls", first), ("b.graphqls", "type Film { title: String }")]).unwrap();
    assert!(code.contains("pub struct Film ="));
    let error = generate_from_sources(&[("a.graphqls", first), ("broken.graphqls", "type Film {")]).unwrap_err();
    assert!(error.to_string().contains("broken.graphqls"), "{error}");
}

#[test]
fn backing_data_of_another_module_is_left_out() {
    let own = "extend type Query { film: Film own: BackingData @backingData(class: \"crate::Own\") }";
    let other = "type Film { title: String cast: BackingData @backingData(class: \"crate::Cast\") }";
    let code = generate_for_module(&[("own", own), ("other", other)], |file| file.ends_with("own")).unwrap();
    assert!(code.contains("BackingData<crate::Own>") && code.contains("pub fn title("), "{code}");
    assert!(!code.contains("crate::Cast") && !code.contains("pub fn cast("), "{code}");
}

#[test]
fn a_module_can_only_check_access_to_what_is_its_own() {
    let own = "extend type Query { film: Film } type Film { title: String } extend type Actor { age: Int }";
    let other = "type Actor { name: String } extend type Mutation { save(id: ID!): Int @resolver }";
    let sources = [("own", own), ("other", other)];
    let checked = |own_file: &str| {
        let code = generate_for_module(&sources, |file| file.ends_with(own_file)).unwrap();
        let impls =
            code.lines().filter_map(|line| line.strip_prefix("impl ::cortenql::module::api::access_check::Own"));
        impls.map(|line| line.trim_end_matches([' ', '{', '}']).to_owned()).collect::<Vec<_>>()
    };
    // Without the root types, whose objects are never checked, and without what CortenQL adds, such as `PageInfo`.
    let own = ["Type for Film", "Field for film::Title", "Field for actor::Age", "Field for query::Film"];
    assert_eq!(own, checked("own")[..]);
    assert_eq!(["Type for Actor", "Field for actor::Name", "Field for mutation::Save"], checked("other")[..]);
}

#[test]
fn a_schema_has_to_follow_the_rules_of_cortenql() {
    let connection = "extend type Query { films(first: Int!, after: String): FilmConnection @resolver }
        type Film { title: String }
        type FilmEdge @edge { node: Film cursor: String! }
        type FilmConnection @connection { edges: [FilmEdge] pageInfo: PageInfo! }";
    let refused = |sdl: &str| generate_from_sources(&[("film.graphqls", sdl)]).unwrap_err().to_string();
    let error = refused(connection);
    assert!(error.contains("film.graphqls:Query.films.first: "), "{error}");
    assert!(generate_from_sources(&[("film.graphqls", &connection.replace("Int!", "Int"))]).is_ok());

    // Every problem is listed, each on its own line.
    let error = refused("extend type Query { film(id: Int): String size: Length } scalar Length");
    assert_eq!(2, error.lines().count(), "{error}");
}
