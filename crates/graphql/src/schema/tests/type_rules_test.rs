use super::{assert_errors, get, schema, schema_of_files, validate, Expected};
use crate::default_schema_factory::DEFAULT_SCALARS;
use crate::schema::schema_provenance::SchemaProvenance;
use crate::schema::validation::type_rules::{
    BackingDataFieldsRule, FieldArgumentsRequireResolverRule, IdOfTypeValidationRule, NoCustomScalarsRule,
    NoResolverOnInterfaceFieldsRule, NoSubscriptionsRule, NoTypeResolverOnNonNodeObjectsRule,
    NodeInterfaceIdConsistencyRule, PluginScalarReferencesRule, StructuralDirectivesOnBaseTypeRule,
};
use crate::schema::validation::{SchemaValidator, ValidationRule};
use crate::type_definition_registry::GRAPHQL_SPECIFICATION_SCALARS;

fn check(rule: impl ValidationRule + 'static, sdl: &str, expected: &[Expected<'_>]) {
    assert_errors(&validate(rule, &schema(sdl)), expected, sdl);
}

#[test]
fn subscriptions_are_not_allowed() {
    let code = "SUBSCRIPTION_NOT_ALLOWED";
    check(NoSubscriptionsRule, "type Query { a: Int }  type Mutation { b(value: String): String }", &[]);
    check(NoSubscriptionsRule, "type Subscription { _: String }", &[]);
    check(NoSubscriptionsRule, "type Subscription { _: String onFoo: String }", &[(code, &["Subscription"])]);
    let renamed = "schema { query: Query subscription: Events }  type Query { a: Int }
        type Events { onFoo: String onBar: String }";
    check(NoSubscriptionsRule, renamed, &[(code, &["Events"]), (code, &["Events"])]);
    let errors = validate(NoSubscriptionsRule, &schema(renamed));
    let paths: Vec<_> = errors.into_iter().map(|error| error.location.path).collect();
    assert_eq!(paths, [["Events", "onFoo"], ["Events", "onBar"]]);
}

#[test]
fn only_allowed_scalars_are_defined() {
    let rule = || NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS);
    let code = "CUSTOM_SCALAR_NOT_ALLOWED";
    check(rule(), "type Query { a: String b: Int c: Float d: Boolean e: ID }", &[]);
    check(rule(), "scalar string  scalar BOOLEAN", &[]);
    let allowed = ["DateTime", "Boolean", "Float", "ID", "Int", "String"];
    check(rule(), "scalar DateTime  scalar URL", &[(code, &allowed), (code, &["URL"])]);
    let more = NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS.into_iter().chain(["DateTime"]));
    check(more, "scalar DateTime", &[]);
    let errors = validate(rule(), &schema_of_files(&[("custom_scalar.graphqls", "scalar DateTime")]));
    assert_eq!(errors[0].location.to_string(), "custom_scalar.graphqls:DateTime");
}

const PLUGIN: &str = "cortenql/schema/plugin/dev.federation/source/scalars.graphqls";
const PLUGIN_TOO: &str = "cortenql/schema/plugin/dev.federation/source/types.graphqls";
const MODULE: &str = "cortenql/schema/module/catalog/source/types.graphqls";

fn plugin_scalar_errors(files: &[(&str, &str)]) -> Vec<(&'static str, String)> {
    let allowed = NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS.into_iter().chain(DEFAULT_SCALARS));
    let validator = SchemaValidator::new(vec![vec![Box::new(allowed), Box::new(PluginScalarReferencesRule)]]);
    let errors = validator.validate(&schema_of_files(files));
    errors.into_iter().map(|error| (error.code, error.location.to_string())).collect()
}

#[test]
fn plugin_scalars_are_for_arguments_of_the_same_plugin() {
    let files = [
        (PLUGIN, "scalar FieldSet"),
        (PLUGIN_TOO, "directive @key(fields: [FieldSet!]) on OBJECT"),
        (MODULE, "type Product @key(fields: [\"id\"]) { id: ID }"),
        ("cortenql/schema/application/source/schemabase/query.graphqls", "type Query { product: Product }"),
        (
            "cortenql/schema/plugin/other.owner/generated/dev.federation/fields.graphqls",
            "extend type Query { entities(representations: [FieldSet!]!): String }",
        ),
    ];
    assert_eq!(plugin_scalar_errors(&files), []);
    assert!(SchemaProvenance::is_plugin_scalar(get(&schema_of_files(&files), "FieldSet")));

    let code = "PLUGIN_SCALAR_REFERENCE_NOT_ALLOWED";
    let sdl = "scalar FieldSet  type Query { invalid: [FieldSet!] }  input Input { invalid: FieldSet }
        interface Interface { invalid: FieldSet }";
    let expected =
        ["Query.invalid", "Input.invalid", "Interface.invalid"].map(|path| (code, format!("{PLUGIN}:{path}")));
    assert_eq!(plugin_scalar_errors(&[(PLUGIN, sdl)]), expected);
}

#[test]
fn the_file_of_the_reference_decides_which_plugin_it_is_from() {
    let other = "cortenql/schema/plugin/dev.other/source/extension.graphqls";
    let generated = "cortenql/schema/plugin/dev.federation/generated/dev.other/directive.graphqls";
    let errors = plugin_scalar_errors(&[
        (PLUGIN, "scalar FieldSet  type Query { own(arg: FieldSet): String }"),
        (MODULE, "extend type Query { module(arg: [FieldSet!]): String }"),
        (other, "extend type Query { other(arg: FieldSet): String }"),
        (generated, "directive @other(arg: FieldSet) on OBJECT"),
    ]);
    assert!(errors.iter().all(|(code, _)| *code == "PLUGIN_SCALAR_REFERENCE_NOT_ALLOWED"));
    let mut files: Vec<_> = errors.iter().map(|(_, location)| location.split(':').next().unwrap()).collect();
    files.sort_unstable();
    let mut expected = [MODULE, other, generated];
    expected.sort_unstable();
    assert_eq!(files, expected);
}

#[test]
fn only_plugins_add_scalars() {
    let application = "cortenql/schema/application/source/schemabase/types.graphqls";
    let errors = plugin_scalar_errors(&[
        (application, "scalar Custom  type Query { json: JSON }  scalar JSON"),
        (MODULE, "scalar Module"),
    ]);
    let code = "CUSTOM_SCALAR_NOT_ALLOWED";
    assert_eq!(errors, [(code, format!("{application}:Custom")), (code, format!("{MODULE}:Module"))]);
}

#[test]
fn backing_data_goes_with_its_directive_on_objects() {
    let directive = "@backingData(class: \"MyData\")";
    let on_interface: Expected = ("BACKING_DATA_ON_INTERFACE_FIELD", &[]);
    for (sdl, expected) in [
        (format!("type Query {{ plain: String data: BackingData {directive} }}"), vec![]),
        (
            "type Query { data: BackingData }".to_owned(),
            vec![("BACKING_DATA_MISSING_DIRECTIVE", &["Query.data", "Missing @backingData directive"][..])],
        ),
        (
            format!("type Query {{ a: Int }}  extend type Query {{ data: String {directive} }}"),
            vec![("BACKING_DATA_MISSING_TYPE", &["Query.data", "Missing BackingData type"])],
        ),
        (
            format!(
                "interface I {{ a: BackingData b: String {directive} }}
                 extend interface I {{ c: BackingData {directive} }}"
            ),
            vec![on_interface; 3],
        ),
        (
            "input In { field: BackingData }  extend input In { more: [BackingData] }".to_owned(),
            vec![
                ("BACKING_DATA_ON_INPUT_FIELD", &["In.field", "input field"]),
                ("BACKING_DATA_ON_INPUT_FIELD", &["In.more"]),
            ],
        ),
        (format!("input In {{ field: String {directive} }}"), vec![]),
        (
            format!(
                "interface I {{ data: BackingData {directive} }}
                 type T implements I {{ data: BackingData {directive} }}"
            ),
            vec![on_interface, ("BACKING_DATA_IMPLEMENTED_INTERFACE_FIELD", &["T.data"])],
        ),
    ] {
        let preamble = "scalar BackingData
            directive @backingData(class: String!) on FIELD_DEFINITION | INPUT_FIELD_DEFINITION";
        check(BackingDataFieldsRule, &format!("{preamble} {sdl}"), &expected);
    }
}

#[test]
fn id_of_names_a_node() {
    let not_found = "ID_OF_TYPE_NOT_FOUND";
    let not_node = "ID_OF_TYPE_NOT_NODE";
    for (ty, expected) in [
        ("Node", None),
        ("MyNode", None),
        ("MyInterface", None),
        ("Ghost", Some((not_found, &["Ghost", "references undefined type"][..]))),
        ("NotANode", Some((not_node, &["NotANode", "references non-Node type"]))),
        ("Status", Some((not_node, &["Status"]))),
    ] {
        let id_of = format!("@idOf(type: \"{ty}\")");
        let sdl = format!(
            "directive @idOf(type: String!) on FIELD_DEFINITION | INPUT_FIELD_DEFINITION | ARGUMENT_DEFINITION
             interface Node {{ id: ID! }}  interface MyInterface implements Node {{ id: ID! }}
             type MyNode implements Node {{ id: ID! }}  type NotANode {{ name: String }}  enum Status {{ ACTIVE }}
             type Query {{ a: ID {id_of} b(id: ID! {id_of}): String }}  input I {{ nodeId: ID! {id_of} }}"
        );
        check(IdOfTypeValidationRule, &sdl, &[expected; 3].into_iter().flatten().collect::<Vec<_>>());
    }
}

#[test]
fn the_id_of_a_node_is_only_declared_by_nodes() {
    let code = "NODE_INTERFACE_ID_INCONSISTENT";
    for (sdl, expected) in [
        ("type A implements Node { id: ID! }", vec![]),
        ("interface Foo { id: ID! }  type A implements Node & Foo { id: ID! }", vec![(code, &["A", "Foo"][..])]),
        (
            "interface Foo { id: ID! }  interface Bar implements Node & Foo { id: ID! }
             type Concrete implements Bar & Foo & Node { id: ID! }",
            vec![(code, &["Bar", "Foo"]), (code, &["Concrete", "Foo"])],
        ),
        ("interface Foo implements Node { id: ID! }  type A implements Node & Foo { id: ID! }", vec![]),
        ("interface Foo { name: String }  type A implements Node & Foo { id: ID! name: String }", vec![]),
        ("interface Foo { id: String }  type A implements Foo { id: String }", vec![]),
        (
            "interface Foo { id: ID! }  interface Baz { id: ID! }  type A implements Node & Foo & Baz { id: ID! }",
            vec![(code, &["Foo"]), (code, &["Baz"])],
        ),
    ] {
        check(NodeInterfaceIdConsistencyRule, &format!("interface Node {{ id: ID! }} {sdl}"), &expected);
    }
}

#[test]
fn structural_directives_are_on_the_definition() {
    for name in ["connection", "edge", "namespaceType"] {
        let directive = format!("@{name}");
        let preamble = format!("directive {directive} on OBJECT");
        let good = format!("{preamble} type T {directive} {{ a: Int }}  extend type T {{ b: Int }}");
        let bad = format!("{preamble} type T {{ a: Int }}  extend type T {directive} {{ b: Int }}");
        check(StructuralDirectivesOnBaseTypeRule, &good, &[]);
        check(StructuralDirectivesOnBaseTypeRule, &bad, &[("STRUCTURAL_DIRECTIVE_ON_EXTENSION", &[&directive, "T"])]);
    }
}

#[test]
fn fields_with_arguments_need_a_resolver() {
    let code = "FIELD_WITH_ARGS_MISSING_RESOLVER";
    for (sdl, expected) in [
        ("type Query { search(query: String!): String @resolver  greeting: String }", vec![]),
        (
            "type Query { search(query: String!): String lookup(id: ID!): String greeting: String }
             type Mutation { update(id: ID!): String }",
            vec![(code, &["Query.search", "@resolver"][..]), (code, &["Query.lookup"]), (code, &["Mutation.update"])],
        ),
        ("type User @resolver { photo(size: Int!): String }", vec![(code, &["User.photo"])]),
        ("type Query { listings(region: String!): Listings }  type Listings @namespaceType { a: Int }", vec![]),
        ("type Listings @namespaceType { search(query: String!): String }", vec![(code, &["Listings.search"])]),
        ("interface I { search(query: String!): String }", vec![]),
    ] {
        let preamble = "directive @resolver on OBJECT | FIELD_DEFINITION  directive @namespaceType on OBJECT";
        check(FieldArgumentsRequireResolverRule, &format!("{preamble} {sdl}"), &expected);
    }
}

#[test]
fn interface_fields_have_no_resolver() {
    let code = "RESOLVER_ON_INTERFACE_FIELD";
    let sdl = "directive @resolver on FIELD_DEFINITION
        interface Entity { id: ID! displayName: String @resolver }
        extend interface Entity { photo: String @resolver }
        type User implements Entity { id: ID! displayName: String photo: String name: String @resolver }";
    let expected: [Expected; 2] = [
        (code, &["Entity.displayName", "@resolver", "concrete object fields"]),
        (code, &["Entity.photo", "@resolver"]),
    ];
    check(NoResolverOnInterfaceFieldsRule, sdl, &expected);
}

#[test]
fn only_nodes_have_a_type_resolver() {
    let found = |profile, extension| {
        let schema = schema_of_files(&[
            ("base.graphqls", "directive @resolver on FIELD_DEFINITION | OBJECT  interface Node { id: ID! }"),
            ("user.graphqls", "type User implements Node @resolver { id: ID! }"),
            ("profile.graphqls", profile),
            ("extension.graphqls", extension),
        ]);
        let errors = validate(NoTypeResolverOnNonNodeObjectsRule, &schema);
        errors.into_iter().map(|error| (error.code, error.location.to_string())).collect::<Vec<_>>()
    };
    let code = "RESOLVER_ON_NON_NODE_OBJECT";
    let more = "extend type Profile { more: Int }";
    let plain = "type Profile { name: String @resolver }";
    assert_eq!(found(plain, more), []);
    let expected = [(code, "profile.graphqls:Profile".to_owned())];
    assert_eq!(found("type Profile @resolver { name: String }", more), expected);
    let expected = [(code, "extension.graphqls:Profile".to_owned())];
    assert_eq!(found(plain, "extend type Profile @resolver"), expected);
}
