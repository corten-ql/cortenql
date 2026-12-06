use super::{schema, validate};
use crate::schema::validation::scope_directives_rule::ScopeDirectivesRule;

/// `@s("a", "b")` is short for `@scope(to: ["a", "b"])`.
fn check(sdl: &str, expected: &[(&str, &str)]) {
    let sdl = sdl.replace("@s(", "@scope(to: [").replace("\")", "\"])");
    let sdl = format!(
        "scalar BackingData  directive @backingData(class: String!) on FIELD_DEFINITION
         directive @namespaceType on OBJECT  directive @parent on FIELD_DEFINITION
         directive @scope(to: [String!]!) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION
         directive @tenantLocal on FIELD_DEFINITION {sdl}"
    );
    let sdl = sdl.replace("class: \"MyData\"])", "class: \"MyData\")");
    let schema = super::try_schema(&sdl).unwrap();
    let errors = validate(ScopeDirectivesRule { validate_scope_consistency: true }, &schema);
    let errors: Vec<_> = errors.iter().map(|error| (error.code, error.message.as_str())).collect();
    assert_eq!(errors, expected, "{sdl}");
}

#[test]
fn consistent_scopes_are_valid() {
    for sdl in [
        r#"type Query @s("v") { o1: O1 o2: O2 union: Union }
           interface Interface @s("v", "block") { interfaceField: String }
           type O1 @s("*") { f1: Int }  extend type O1 @s("v") { f2: Int }
           type O2 @s("v", "v:private", "v:public") { f1: String }
           extend type O2 implements Interface @s("v:private") { interfaceField: String }
           union Union @s("v", "v:public", "block") = O1
           extend union Union @s("v:private", "v", "v:public") = O2"#,
        // A field counts in its scopes even if its type is not in all of them.
        r#"type Child @s("v") { value: String }  type Parent @s("v", "v:public") { child: Child }"#,
        r#"interface I1 @s("v") { name: String }  type O1 @s("v", "v:public") { name: String }
           extend type O1 implements I1 @s("v")"#,
        r#"interface Node @s("v") { id: ID }  interface User @s("v") { name: String }
           extend interface User implements Node @s("v") { id: ID more: String }
           type Guest implements User & Node @s("v") { id: ID name: String more: String }"#,
        // These fields are not for clients, so an extension with only them needs no scope.
        r#"type Parent @s("v") { value: String }  type O1 @s("v") { value: String }
           extend type O1 { parent: Parent @parent }  extend type O1 { local: ID @tenantLocal }
           extend type O1 { data: [BackingData!]! @backingData(class: "MyData") }"#,
    ] {
        check(sdl, &[]);
    }
}

#[test]
fn tenant_local_fields_are_scalars() {
    check(
        r#"type Query @s("v") { visible: String a: String @tenantLocal b: Int! @tenantLocal
           c: [Boolean!]! @tenantLocal  d: BackingData @backingData(class: "MyData") @tenantLocal }"#,
        &[],
    );
    let code = "TENANT_LOCAL_FIELD_TYPE_NOT_SCALAR";
    let message = |field: &str, ty: &str| {
        format!(
            "Field Query.{field} has @tenantLocal but returns non-scalar type {ty}. \
             @tenantLocal fields may only return scalar or BackingData types."
        )
    };
    check(
        r#"type Query @s("v") { visible: String o: O @tenantLocal i: I @tenantLocal
           u: U @tenantLocal e: E @tenantLocal }
           type O { value: String }  interface I { value: String }  union U = O  enum E { VALUE }"#,
        &[
            (code, &message("o", "O")),
            (code, &message("i", "I")),
            (code, &message("u", "U")),
            (code, &message("e", "E")),
        ],
    );
}

#[test]
fn tenant_local_fields_are_not_in_interfaces() {
    let on_interface = "TENANT_LOCAL_INTERFACE_FIELD";
    let inherited = "TENANT_LOCAL_IMPLEMENTED_INTERFACE_FIELD";
    let on_interface_message = |field: &str| {
        format!(
            "Field {field} has @tenantLocal but is declared on an interface. \
             @tenantLocal is not allowed on interface fields."
        )
    };
    let inherited_message = |field: &str| {
        format!(
            "Field {field} has @tenantLocal but implements an interface field. \
             @tenantLocal is not allowed on fields inherited from interfaces."
        )
    };
    check(
        r#"interface Named @s("v") { name: String @tenantLocal description: String }
           type User implements Named @s("v") { id: ID name: String description: String }"#,
        &[(on_interface, &on_interface_message("Named.name"))],
    );
    check(
        r#"interface Named @s("v") { name: String }
           type User implements Named @s("v") { id: ID name: String @tenantLocal }"#,
        &[(inherited, &inherited_message("User.name"))],
    );
    check(
        r#"interface Node @s("v") { id: ID }
           interface Resource implements Node @s("v") { id: ID @tenantLocal name: String }
           type Image implements Resource & Node @s("v") { id: ID name: String }"#,
        &[(on_interface, &on_interface_message("Resource.id")), (inherited, &inherited_message("Resource.id"))],
    );
    check(
        r#"interface User @s("v") { name: String }  extend interface User { internal: String @tenantLocal }
           type Guest implements User @s("v") { name: String internal: String @tenantLocal }"#,
        &[(on_interface, &on_interface_message("User.internal")), (inherited, &inherited_message("Guest.internal"))],
    );
}

#[test]
fn extensions_do_not_expand_the_scopes() {
    check(
        r#"type O1 @s("v") { f1: Int }  extend type O1 @s("v", "v:public") { f2: Int }"#,
        &[(
            "SCOPE_EXTENSION_EXPANDS_BASE",
            "Extension definition on type O1 cannot expand scope from [v] to [v, v:public]",
        )],
    );
}

#[test]
fn every_scope_has_a_field() {
    let code = "OBJECT_OR_INTERFACE_SCOPE_WITHOUT_FIELDS";
    check(
        r#"interface I @s("v", "v:public", "v:tools")  extend interface I @s("v") { data: String }"#,
        &[
            (code, "interface I declares scope v:public but has no fields in that scope"),
            (code, "interface I declares scope v:tools but has no fields in that scope"),
        ],
    );
    for fields in [
        "",
        "{ internal: String @tenantLocal }",
        "{ parent: Parent @parent }",
        "{ data: BackingData @backingData(class: \"MyData\") }",
    ] {
        check(
            &format!(
                r#"type Parent @s("v", "v:public") {{ value: String }}
                   type O1 @s("v", "v:public") {fields}  extend type O1 @s("v") {{ only: String }}"#
            ),
            &[(code, "type O1 declares scope v:public but has no fields in that scope")],
        );
    }
}

#[test]
fn union_extensions_have_the_common_scopes() {
    let code = "UNION_EXTENSION_SCOPE_INTERSECTION_MISMATCH";
    let start = "Extension definition on union type Union has scopes [v:private, v, block] that is not the \
                 intersection of Union scopes [v, block] and";
    check(
        r#"type O1 @s("v", "v:public") { f1: Int }  type O2 @s("v") { f1: Int }  type O3 @s("block") { f1: Int }
           union Union @s("v", "block") = O1  extend union Union @s("v:private", "v", "block") = O2 | O3"#,
        &[(code, &format!("{start} O2 scopes [v]")), (code, &format!("{start} O3 scopes [block]"))],
    );
}

#[test]
fn interfaces_are_implemented_in_common_scopes() {
    check(
        r#"interface I1 @s("v") { f1: Int f2: Boolean }  type O1 @s("v", "v:public", "block") { f1: Int }
           extend type O1 implements I1 @s("v", "block") { f2: Boolean f3: String }"#,
        &[(
            "IMPLEMENTED_INTERFACE_EXTENSION_SCOPE_MISMATCH",
            "Extension definition on O1 that implements interface I1 has scopes [v, block] that is not a subset of \
             the intersection of O1 scopes [v, v:public, block] and I1 scopes [v]",
        )],
    );
    check(
        r#"interface I1 @s("v", "v:public", "user") { f1: Int f2: Boolean f3: String }
           type O1 @s("v", "v:public", "block") { f1: Int }
           extend type O1 implements I1 @s("v", "v:public") { f2: Boolean }  extend type O1 @s("v") { f3: String }"#,
        &[(
            "IMPLEMENTED_INTERFACE_FIELD_SCOPE_MISSING",
            "O1.f3 is required to implement I1, but is not in scope v:public",
        )],
    );
    // The type of the field has to be in the scope as well.
    check(
        r#"type Inner @s("v") { a: Int }  interface I1 @s("v", "v:public") { f1: Int inner: Inner }
           type O1 @s("v", "v:public") { f1: Int }
           extend type O1 implements I1 @s("v", "v:public") { inner: Inner }"#,
        &[(
            "IMPLEMENTED_INTERFACE_FIELD_SCOPE_MISSING",
            "O1.inner is required to implement I1, but is not in scope v:public",
        )],
    );
}

#[test]
fn extensions_declare_their_scopes() {
    let code = "OBJECT_OR_INTERFACE_EXTENSION_SCOPE_DIRECTIVE_MISSING";
    for (sdl, message) in [
        (
            r#"type User @s("v") { name: String }  extend type User { displayName: String local: ID @tenantLocal }"#,
            "type User must declare @scope because it adds non-tenant-local field(s): [displayName].",
        ),
        (
            r#"interface User @s("v") { name: String }  extend interface User { displayName: String }"#,
            "interface User must declare @scope because it adds non-tenant-local field(s): [displayName].",
        ),
        (
            r#"interface Node @s("v") { id: ID }  interface User @s("v") { name: String }
               extend interface User implements Node { id: ID }"#,
            "interface User must declare @scope because it adds non-tenant-local field(s): [id] and implemented \
             interface(s): [Node].",
        ),
        (
            r#"type Factory @namespaceType @s("v") { create: String }  extend type Factory { find: String }"#,
            "type Factory must declare @scope because it adds non-tenant-local field(s): [find].",
        ),
    ] {
        check(sdl, &[(code, &format!("Extension definition on {message}"))]);
    }
}

#[test]
fn consistency_is_only_checked_on_request() {
    let schema = schema(
        "directive @scope(to: [String!]!) repeatable on OBJECT
         type Query @scope(to: [\"*\"]) { a: String }  extend type Query { b: String }",
    );
    let errors = |validate_scope_consistency| validate(ScopeDirectivesRule { validate_scope_consistency }, &schema);
    assert!(errors(false).is_empty());
    assert_eq!(errors(true).len(), 1);
}
