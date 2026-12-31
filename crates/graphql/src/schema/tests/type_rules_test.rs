use super::{assert_errors, schema, schema_of_files, validate, Expected};
use crate::schema::validation::type_rules::{
    BackingDataFieldsRule, FieldArgumentsRequireResolverRule, IdOfConsistencyRule, IdOfTypeValidationRule,
    MutationAndSubscriptionResolversRule, NoCustomScalarsRule, NoResolverOnInterfaceFieldsRule,
    NoTypeResolverOnNonNodeObjectsRule, NodeInterfaceIdConsistencyRule, NodesRequireResolverRule,
    SelectiveResolverNeedsSubfieldsRule, StructuralDirectivesOnBaseTypeRule, SubscriptionFieldsRule,
};
use crate::schema::validation::ValidationRule;
use crate::type_definition_registry::GRAPHQL_SPECIFICATION_SCALARS;

fn check(rule: impl ValidationRule + 'static, sdl: &str, expected: &[Expected<'_>]) {
    assert_errors(&validate(rule, &schema(sdl)), expected, sdl);
}

#[test]
fn subscription_fields_have_resolvers() {
    let code = "SUBSCRIPTION_FIELD_MISSING_RESOLVER";
    let resolver = "directive @resolver on FIELD_DEFINITION ";
    check(SubscriptionFieldsRule, "type Query { a: Int }  type Mutation { b(value: String): String }", &[]);
    check(SubscriptionFieldsRule, "type Subscription { _: String }", &[]);
    check(SubscriptionFieldsRule, &format!("{resolver} type Subscription {{ onFoo: String @resolver }}"), &[]);
    let renamed = format!(
        "{resolver} schema {{ query: Query subscription: Events }}  type Query {{ a: Int }}
        type Events {{ onFoo: String onBar: String @resolver onBaz: String }}"
    );
    check(SubscriptionFieldsRule, &renamed, &[(code, &["Events.onFoo"]), (code, &["Events.onBaz"])]);
}

#[test]
fn a_selective_resolver_needs_something_to_select_from() {
    let sdl = |field: &str| {
        format!(
            "directive @resolver(isSelective: Boolean! = false) on FIELD_DEFINITION  type Query {{ a: {field} }}
            enum E {{ A }}  type Film {{ a: Int }}  union U = Film  interface I {{ a: Int }}"
        )
    };
    for (type_name, name) in [("Int!", "type Int."), ("[E]", "type E.")] {
        let field = format!("{type_name} @resolver(isSelective: true)");
        let expected: Expected = ("SELECTIVE_RESOLVER_WITHOUT_SUBFIELDS", &["Query.a", name]);
        check(SelectiveResolverNeedsSubfieldsRule, &sdl(&field), &[expected]);
    }
    for field in ["Int @resolver(isSelective: false)", "Int @resolver"] {
        check(SelectiveResolverNeedsSubfieldsRule, &sdl(field), &[]);
    }
    for type_name in ["Film!", "[U]", "I"] {
        check(SelectiveResolverNeedsSubfieldsRule, &sdl(&format!("{type_name} @resolver(isSelective: true)")), &[]);
    }
}

#[test]
fn mutations_and_subscriptions_are_neither_selective_nor_batching() {
    let directives =
        "directive @resolver(isSelective: Boolean! = false, isBatching: Boolean! = false) on FIELD_DEFINITION
        directive @namespaceType on OBJECT  type Film { a: Int }";
    let code = "UNSUPPORTED_RESOLVER_ARGUMENT";
    let rule = MutationAndSubscriptionResolversRule;
    let sdl = format!(
        "{directives}  type Query {{ a: Film @resolver(isSelective: true, isBatching: true) }}
        type Mutation {{ b: Film @resolver(isSelective: false) c: Film }}  type Subscription {{ d: Film @resolver }}"
    );
    check(rule, &sdl, &[]);

    let sdl = format!(
        "{directives}  schema {{ query: Query mutation: Changes subscription: Events }}  type Query {{ a: Int }}
        type Changes {{ b: Film @resolver(isBatching: true) films: Films }}
        type Films @namespaceType {{ publish: Film @resolver(isSelective: true) again: Films }}
        type Events {{ d: Film @resolver(isSelective: true, isBatching: true) }}"
    );
    let expected: [Expected; 4] = [
        (code, &["Events.d", "isSelective", "subscription"]),
        (code, &["Events.d", "isBatching", "subscription"]),
        (code, &["Changes.b", "isBatching", "mutation"]),
        (code, &["Films.publish", "isSelective", "mutation"]),
    ];
    check(MutationAndSubscriptionResolversRule, &sdl, &expected);
}

#[test]
fn only_allowed_scalars_are_defined() {
    let rule = || NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS);
    let code = "CUSTOM_SCALAR_NOT_ALLOWED";
    check(rule(), "type Query { a: String b: Int c: Float d: Boolean e: ID }", &[]);
    check(rule(), "scalar string  scalar BOOLEAN", &[(code, &["'string'"]), (code, &["'BOOLEAN'"])]);
    let allowed = ["DateTime", "Boolean", "Float", "ID", "Int", "String"];
    check(rule(), "scalar DateTime  scalar URL", &[(code, &allowed), (code, &["URL"])]);
    let more = NoCustomScalarsRule::new(GRAPHQL_SPECIFICATION_SCALARS.into_iter().chain(["DateTime"]));
    check(more, "scalar DateTime", &[]);
    let errors = validate(rule(), &schema_of_files(&[("custom_scalar.graphqls", "scalar DateTime")]));
    assert_eq!(errors[0].location.to_string(), "custom_scalar.graphqls:DateTime");
}

#[test]
fn backing_data_goes_with_its_directive_on_objects() {
    let directive = "@backingData(class: \"crate::MyData\")";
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
        (
            "type Query { field(arg: [BackingData]): Int }".to_owned(),
            vec![("BACKING_DATA_ON_ARGUMENT", &["'arg'", "Query.field"])],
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
fn the_class_of_backing_data_is_a_rust_type() {
    let code = "BACKING_DATA_CLASS_NOT_RUST_TYPE";
    for (class, is_valid) in [
        ("crate::films::Cast", true),
        ("::std::collections::HashMap<String, Vec<crate::r#type::Cast>>", true),
        ("(i32, crate::Cast)", true),
        ("crate::Page<()>", true),
        ("::std::collections::HashMap<String, ( )>", true),
        ("", false),
        ("Cast", false),
        ("Vec<Cast>", false),
        ("crate::Cast>", false),
        ("crate::", false),
        ("crate.films.Cast", false),
        ("crate::Page<(i32, crate::Cast,)>::Item", true),
        ("fn", false),
        ("super::Cast", false),
        ("Vec<self::Cast>", false),
        ("crate", false),
        ("crate::type::Cast", false),
        ("<crate::Cast>", false),
        ("crate::Cast<>", false),
        ("crate::Cast<(,)>", false),
        ("crate::Cast(i32)", false),
        ("(crate::Cast", false),
        ("Vec<crate::Cast> i32", false),
    ] {
        let sdl = format!(
            "scalar BackingData  directive @backingData(class: String!) on FIELD_DEFINITION
             type Query {{ data: BackingData @backingData(class: \"{class}\") }}"
        );
        let parts = ["Query.data", class];
        let expected: &[Expected] = if is_valid { &[] } else { &[(code, &parts)] };
        check(BackingDataFieldsRule, &sdl, expected);
    }
}

#[test]
fn id_of_names_a_node() {
    let not_found = "ID_OF_TYPE_NOT_FOUND";
    let not_node = "ID_OF_TYPE_NOT_NODE";
    for (type_name, expected) in [
        ("Node", None),
        ("MyNode", None),
        ("MyInterface", None),
        ("Ghost", Some((not_found, &["Ghost", "references undefined type"][..]))),
        ("NotANode", Some((not_node, &["NotANode", "references non-Node type"]))),
        ("Status", Some((not_node, &["Status"]))),
    ] {
        let id_of = format!("@idOf(type: \"{type_name}\")");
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
fn id_of_is_on_an_id() {
    let sdl = "directive @idOf(type: String!) on FIELD_DEFINITION | INPUT_FIELD_DEFINITION | ARGUMENT_DEFINITION
        interface Node { id: ID! }  type Query { a: [String] @idOf(type: \"Node\") b(c: Int @idOf(type: \"Node\")): ID }
        input I { ids: [ID!] @idOf(type: \"Node\") }";
    let code = "ID_OF_ON_OTHER_TYPE";
    check(IdOfTypeValidationRule, sdl, &[(code, &["not for String"]), (code, &["not for Int"])]);
}

#[test]
fn types_agree_with_their_interfaces_on_whose_id_it_is() {
    let differs = "ID_OF_DIFFERS_FROM_INTERFACE";
    let (f, g, media) = ("@idOf(type: \"F\")", "@idOf(type: \"G\")", "@idOf(type: \"Media\")");
    for (interface, object, expected) in [
        ("", "", None),
        (f, f, None),
        (media, f, None),
        (f, "", Some((differs, &["T.x has no @idOf", "H.x has @idOf(type: \"F\")"][..]))),
        ("", f, Some((differs, &["T.x has @idOf(type: \"F\")", "H.x has no @idOf"]))),
        (f, g, Some((differs, &["T.x", "H.x"]))),
        (media, g, Some((differs, &["T.x", "H.x"]))),
        (f, media, Some((differs, &["T.x", "H.x"]))),
    ] {
        let sdl = format!(
            "directive @idOf(type: String!) on FIELD_DEFINITION  interface Node {{ id: ID! }}
             interface Media implements Node {{ id: ID! }}  type F implements Node & Media {{ id: ID! {f} }}
             type Other implements Node & Media {{ id: ID! }}  type G implements Node {{ id: ID! }}
             interface H {{ x: ID {interface} }}  type T implements H {{ x: ID {object} }}"
        );
        check(IdOfConsistencyRule, &sdl, expected.as_slice());
    }
    let sdl = format!(
        "directive @idOf(type: String!) on FIELD_DEFINITION  interface Node {{ id: ID! }}
         type F implements Node {{ id: ID! {g} }}  type G implements Node {{ id: ID! }}"
    );
    check(IdOfConsistencyRule, &sdl, &[("ID_OF_ON_NODE_ID", &["F.id"])]);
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

#[test]
fn nodes_have_a_resolver() {
    let sdl = "directive @resolver on OBJECT  interface Node { id: ID! }  interface Named implements Node { id: ID! }
        type User implements Node @resolver { id: ID! }  type Film { id: ID! }
        type Series { id: ID! }  extend type Series implements Node @resolver
        type Book implements Node { id: ID! }";
    check(NodesRequireResolverRule, sdl, &[("NODE_MISSING_RESOLVER", &["Type Book", "Add @resolver"])]);
}
