use std::collections::BTreeSet;

use apollo_compiler::ast::DirectiveDefinition;
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use crate::graph_ql_schema::{get_children_for_type, GraphQLSchema, SchemaChild};
use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::ScopeDirectiveParser;
use crate::scoped_schema_builder::{SchemaScopingMode, SchemaView, ScopedSchemaBuilder};
use crate::tests::{has_field, interfaces, key_names, schema_with_defaults};

const FIXTURE_SCOPES: [&str; 4] = ["test-scope:public", "test-scope:data", "test-scope:private", "some-other-scope"];

fn unscoped(sdl: &str) -> ScopedSchemaBuilder {
    ScopedSchemaBuilder::new(schema_with_defaults(sdl), SchemaScopingMode::Unscoped)
}

fn scope_aware(sdl: &str, scopes: &[&str]) -> ScopedSchemaBuilder {
    let mode = SchemaScopingMode::scope_aware(scopes.iter().copied()).unwrap();
    ScopedSchemaBuilder::new(schema_with_defaults(sdl), mode)
}

fn try_scoped(builder: &ScopedSchemaBuilder, scopes: &[&str]) -> Result<GraphQLSchema, Throwable> {
    Ok(builder.build(&SchemaView::scoped(scopes.iter().copied())?)?.filtered)
}

fn scoped(builder: &ScopedSchemaBuilder, scopes: &[&str]) -> GraphQLSchema {
    try_scoped(builder, scopes).unwrap()
}

fn scoped_full(builder: &ScopedSchemaBuilder, scopes: &[&str]) -> GraphQLSchema {
    builder.build_scoped_full(scopes.iter().copied()).unwrap().filtered
}

fn view(builder: &ScopedSchemaBuilder, view: SchemaView) -> GraphQLSchema {
    builder.build(&view).unwrap().filtered
}

fn assert_query_fields(schema: &GraphQLSchema, present: &[&str], absent: &[&str]) {
    for field in present {
        assert!(has_field(schema, "Query", field), "Query.{field} should be there");
    }
    for field in absent {
        assert!(!has_field(schema, "Query", field), "Query.{field} should be hidden");
    }
}

/// Everything except the order of types and members, without scalars and `@scope`.
fn print(schema: &GraphQLSchema, include_scope_directives: bool) -> String {
    let mut types: Vec<String> = Vec::new();
    for (name, ty) in schema.types.iter().filter(|(_, ty)| !ty.is_built_in() && !ty.is_scalar()) {
        let mut members: Vec<String> = get_children_for_type(ty)
            .unwrap()
            .iter()
            .map(|child| match child {
                SchemaChild::Field(f) => f.to_string(),
                SchemaChild::InputField(f) => f.to_string(),
                SchemaChild::EnumValue(v) => v.to_string(),
                SchemaChild::Interface(name) => format!("implements {name}"),
                SchemaChild::UnionMember(name) => format!("| {name}"),
            })
            .collect();
        members.sort();
        let directives: Vec<String> = ty
            .directives()
            .iter()
            .filter(|d| include_scope_directives || d.name != "scope")
            .map(|d| d.to_string())
            .collect();
        let description = ty.description().map(|d| d.to_string()).unwrap_or_default();
        types.push(format!("# {description}\n{name} {}\n  {}\n", directives.join(" "), members.join("\n  ")));
    }
    types.sort();
    types.concat()
}

macro_rules! fixture {
    ($path:literal) => {
        include_str!(concat!("fixtures/scopes/", $path, ".graphqls"))
    };
}

fn assert_equals_fixture(actual: &GraphQLSchema, expected: &str) {
    assert_eq!(print(actual, false), print(&schema_with_defaults(expected), false));
}

#[test]
fn full_view_preserves_an_unscoped_schema_without_validation() {
    let builder = unscoped("type Query { publicField: String tenantOnly: String @tenantLocal }");
    assert_query_fields(&view(&builder, SchemaView::Full), &["publicField", "tenantOnly"], &[]);
}

#[test]
fn only_internal_views_show_bypass_policy_check() {
    let builder = scope_aware(
        r#"
        directive @bypassPolicyCheck on FIELD
        type Query @scope(to: ["public"]) { publicField: String }
        "#,
        &["public"],
    );
    let shows = |schema: GraphQLSchema| schema.directive_definitions.contains_key("bypassPolicyCheck");
    assert!(shows(view(&builder, SchemaView::Full)));
    assert!(!shows(view(&builder, SchemaView::Base)));
    assert!(!shows(scoped(&builder, &["public"])));
    assert!(shows(scoped_full(&builder, &["public"])));
}

#[test]
fn does_not_transform_the_full_schema() {
    let builder = scope_aware(fixture!("simple/source"), &FIXTURE_SCOPES);
    let full = view(&builder, SchemaView::Full);
    assert_equals_fixture(&full, fixture!("simple/test-scope__all"));

    let expected = schema_with_defaults(fixture!("simple/test-scope-with-directives__all"));
    assert_eq!(print(&full, true), print(&expected, true));
    let directives = |schema: &GraphQLSchema| -> BTreeSet<String> {
        let locations = |d: &DirectiveDefinition| d.locations.iter().map(|l| l.name()).collect::<BTreeSet<_>>();
        schema.directive_definitions.values().map(|d| format!("{} {:?}", d.name, locations(d))).collect()
    };
    assert_eq!(directives(&full), directives(&expected));
}

#[test]
fn base_view_hides_tenant_local_fields_without_requiring_scopes() {
    let builder = unscoped("type Query { publicField: String internalOnly: String @tenantLocal }");
    assert_query_fields(&view(&builder, SchemaView::Base), &["publicField"], &["internalOnly"]);
}

#[test]
fn base_view_hides_backing_data_fields_without_requiring_scopes() {
    let builder = unscoped(
        r#"
        type Query {
            publicField: String
            backingData: BackingData @backingData(class: "com.airbnb.TestBackingData")
        }
        "#,
    );
    assert_query_fields(&view(&builder, SchemaView::Base), &["publicField"], &["backingData"]);
}

#[test]
fn parent_fields_are_hidden_from_base_and_scoped_schemas() {
    let sdl = r#"
        type Query @scope(to: ["public"]) { user: User }
        type User @scope(to: ["public"]) { name: String parent: Company @parent }
        type Company @scope(to: ["public"]) { name: String }
    "#;
    let builder = scope_aware(sdl, &["public"]);
    for schema in [view(&builder, SchemaView::Base), scoped(&builder, &["public"])] {
        assert!(has_field(&schema, "User", "name"));
        assert!(!has_field(&schema, "User", "parent"));
    }
    assert_eq!(public_members(sdl, "User"), ["name"]);
}

/// The members of a type that its metadata lists for the scope "public".
fn public_members(sdl: &str, type_name: &str) -> Vec<String> {
    let schema = schema_with_defaults(sdl);
    let valid_scopes = BTreeSet::from(["public".to_owned()]);
    let metadata = ScopeDirectiveParser::new(&schema, &valid_scopes).metadata_for_type(type_name).unwrap().unwrap();
    key_names(&metadata.elements_for_scopes["public"]).into_iter().map(str::to_owned).collect()
}

#[test]
fn base_view_removes_types_emptied_by_tenant_local_fields() {
    let builder = unscoped(
        "
        type Query { publicField: String internalOnly: InternalOnly @tenantLocal }
        type InternalOnly { value: String @tenantLocal }
        ",
    );
    let base = view(&builder, SchemaView::Base);
    assert_query_fields(&base, &["publicField"], &["internalOnly"]);
    assert!(!base.types.contains_key("InternalOnly"));
}

const SHARED_AND_INTERNAL: &str = r#"
    type Query @scope(to: ["public", "internal"]) {
        shared: String
        tenantOnly: String @tenantLocal
    }

    extend type Query @scope(to: ["internal"]) {
        internal: String
        internalTenantOnly: String @tenantLocal
    }
"#;

#[test]
fn semantic_views_distinguish_full_base_and_scoped_schemas() {
    let builder = scope_aware(SHARED_AND_INTERNAL, &["public", "internal"]);
    assert_query_fields(&view(&builder, SchemaView::Full), &["tenantOnly", "internal"], &[]);
    assert_query_fields(&view(&builder, SchemaView::Base), &["internal"], &["tenantOnly"]);
    assert_query_fields(&scoped(&builder, &["public"]), &["shared"], &["tenantOnly", "internal"]);
    assert_query_fields(&scoped(&builder, &["public", "internal"]), &["internal"], &["tenantOnly"]);
}

#[test]
fn build_scoped_full_includes_tenant_local_fields_for_requested_scopes() {
    let builder = scope_aware(SHARED_AND_INTERNAL, &["public", "internal"]);
    let public = scoped_full(&builder, &["public"]);
    assert_query_fields(&public, &["tenantOnly"], &["internal", "internalTenantOnly"]);
    let internal = scoped_full(&builder, &["internal"]);
    assert_query_fields(&internal, &["tenantOnly", "internal", "internalTenantOnly"], &[]);
}

#[test]
fn scoped_views_require_scope_aware_schemas_and_known_non_empty_scopes() {
    let none: [&str; 0] = [];
    let is_rejected = |error: Throwable| error.is::<IllegalArgumentException>();
    assert!(is_rejected(SchemaView::scoped(none).unwrap_err()));
    assert!(is_rejected(SchemaView::scoped(["*"]).unwrap_err()));
    assert!(is_rejected(SchemaScopingMode::scope_aware(none).unwrap_err()));
    assert!(is_rejected(SchemaScopingMode::scope_aware(["*"]).unwrap_err()));

    let sdl = "type Query { publicField: String }";
    assert!(is_rejected(try_scoped(&unscoped(sdl), &["public"]).err().unwrap()));
    assert!(is_rejected(try_scoped(&scope_aware(sdl, &["public"]), &["unknown"]).err().unwrap()));
}

#[test]
fn scope_metadata_excludes_tenant_local_and_backing_data_fields() {
    let sdl = r#"
        type Query @scope(to: ["public"]) {
            publicField: String
            internalOnly: String @tenantLocal
            backingData: BackingData @backingData(class: "com.airbnb.TestBackingData")
        }
    "#;
    assert_eq!(public_members(sdl, "Query"), ["publicField"]);
}

const UNSCOPED_TENANT_LOCAL_EXTENSION: &str = r#"
    type Query @scope(to: ["public"]) { publicField: String }
    type Parent @scope(to: ["public"]) { value: String }
    extend type Query {
        internalOnly: String @tenantLocal
        backingData: BackingData @backingData(class: "com.airbnb.TestBackingData")
        parent: Parent @parent
    }
"#;

#[test]
fn unscoped_tenant_local_extensions_are_omitted() {
    let builder = scope_aware(UNSCOPED_TENANT_LOCAL_EXTENSION, &["public"]);
    for schema in [scoped(&builder, &["public"]), scoped_full(&builder, &["public"])] {
        assert_query_fields(&schema, &["publicField"], &["internalOnly", "backingData", "parent"]);
    }
}

#[test]
fn build_scoped_full_requires_explicit_scopes_for_tenant_local_only_extensions() {
    let builder = scope_aware(
        r#"
        type Query @scope(to: ["public"]) { publicField: String }
        extend type Query { internalOnly: String @tenantLocal }
        extend type Query @scope(to: ["public"]) { scopedInternalOnly: String @tenantLocal }
        "#,
        &["public"],
    );
    assert_query_fields(&scoped_full(&builder, &["public"]), &["scopedInternalOnly"], &["internalOnly"]);
}

/// The message of the scope validation error that filtering to "public" fails with.
fn scope_error(sdl: &str, valid_scopes: &[&str]) -> String {
    let error = try_scoped(&scope_aware(sdl, valid_scopes), &["public"]).err().unwrap();
    assert!(error.is::<SchemaScopeValidationError>(), "{error}");
    error.to_string()
}

#[test]
fn mixed_unscoped_extensions_still_require_scope_directives() {
    let error = scope_error(
        r#"
        type Query @scope(to: ["public"]) { publicField: String }
        extend type Query {
            unscopedPublic: String
            backingData: BackingData @backingData(class: "com.airbnb.TestBackingData")
        }
        "#,
        &["public"],
    );
    assert!(error.contains("No scope directives found"), "{error}");
}

#[test]
fn all_views_retain_the_defer_directive() {
    let builder = scope_aware(r#"type Query @scope(to: ["public"]) { publicField: String }"#, &["public"]);
    let views = [view(&builder, SchemaView::Full), view(&builder, SchemaView::Base), scoped(&builder, &["public"])];
    for schema in views {
        let locations: Vec<&str> =
            schema.directive_definitions["defer"].locations.iter().map(|location| location.name()).collect();
        assert_eq!(locations, ["FRAGMENT_SPREAD", "INLINE_FRAGMENT"]);
    }
}

#[test]
fn applies_scopes_to_a_simple_type() {
    let builder = scope_aware(fixture!("simple/source"), &FIXTURE_SCOPES);
    let test_scopes = scoped(&builder, &["test-scope:public", "test-scope:data", "test-scope:private"]);
    assert_equals_fixture(&test_scopes, fixture!("simple/test-scope__some"));
    assert_equals_fixture(&scoped(&builder, &["test-scope:data"]), fixture!("simple/test-scope__data"));
    assert_equals_fixture(&scoped(&builder, &["test-scope:public"]), fixture!("simple/test-scope__public"));
}

#[test]
fn transforms_types_only_connected_by_an_interface() {
    let builder = scope_aware(fixture!("interface-connection/source"), &FIXTURE_SCOPES);
    let filtered = scoped(&builder, &["test-scope:public", "test-scope:data"]);
    assert_equals_fixture(&filtered, fixture!("interface-connection/expected"));
}

#[test]
fn filters_fields_whose_type_is_out_of_scope() {
    let builder = scope_aware(fixture!("filter-fields/source"), &FIXTURE_SCOPES);
    assert_equals_fixture(&scoped(&builder, &["test-scope:public"]), fixture!("filter-fields/test-scope__public"));
    assert_equals_fixture(&scoped(&builder, &["some-other-scope"]), fixture!("filter-fields/some-other-scope"));
}

#[test]
fn allows_referencing_a_type_with_more_scopes() {
    let builder = scope_aware(fixture!("superset-scopes/source"), &FIXTURE_SCOPES);
    assert_equals_fixture(&scoped(&builder, &["some-other-scope"]), fixture!("superset-scopes/expected"));
}

#[test]
fn rejects_scoped_types_retained_by_a_directive() {
    let builder = scope_aware(fixture!("directive-retained-types/source"), &["test-scope", "other-scope"]);
    let error = try_scoped(&builder, &["other-scope"]).err().unwrap();
    assert!(error.downcast_ref::<SchemaScopeValidationError>().unwrap().directive_retained_type);
}

#[test]
fn filters_interface_implementations_declared_outside_the_applied_scope() {
    let builder = scope_aware(
        r#"
        type Query @scope(to: ["public", "private"]) { thing: Thing }
        interface VanityCodeProviding @scope(to: ["public", "private"]) { vanityCode: VanityCode }
        type VanityCode @scope(to: ["public", "private"]) { value: String }
        type Thing @scope(to: ["public", "private"]) { id: ID! }
        extend type Thing implements VanityCodeProviding @scope(to: ["private"]) { vanityCode: VanityCode }
        "#,
        &["public", "private"],
    );
    let (public, private) = (scoped(&builder, &["public"]), scoped(&builder, &["private"]));
    assert!(!has_field(&public, "Thing", "vanityCode"));
    assert!(interfaces(&public, "Thing").is_empty());
    assert!(has_field(&private, "Thing", "vanityCode"));
    assert_eq!(interfaces(&private, "Thing"), ["VanityCodeProviding"]);
}

#[test]
fn keeps_interface_implementations_when_interface_extensions_are_filtered() {
    let builder = scope_aware(
        r#"
        type Query @scope(to: ["public", "private"]) { review: StayReview }
        interface Review @scope(to: ["public", "private"]) { id: ID! }
        extend interface Review @scope(to: ["private"]) { moderationData: String }
        type StayReview implements Review @scope(to: ["public", "private"]) { id: ID! }
        extend type StayReview @scope(to: ["private"]) { moderationData: String }
        "#,
        &["public", "private"],
    );
    for (scope, has_moderation_data) in [("public", false), ("private", true)] {
        let schema = scoped(&builder, &[scope]);
        assert_eq!(interfaces(&schema, "StayReview"), ["Review"]);
        assert_eq!(has_field(&schema, "StayReview", "moderationData"), has_moderation_data);
    }
}

#[test]
fn keeps_interfaces_when_fields_narrow_the_interface_field_types() {
    let builder = scope_aware(
        r#"
        type Query @scope(to: ["public"]) { phoneNumbers: UserPhoneNumberConnection }
        interface ConnectionEdge @scope(to: ["public"]) { cursor: String! node: UserPhoneNumber }
        interface PagedConnection @scope(to: ["public"]) { pageInfo: PageInfo! edges: [ConnectionEdge] }
        type UserPhoneNumber @scope(to: ["public"]) { id: ID! }
        type UserPhoneNumberEdge implements ConnectionEdge @scope(to: ["public"]) {
            cursor: String!
            node: UserPhoneNumber
        }
        type UserPhoneNumberConnection implements PagedConnection @scope(to: ["public"]) {
            pageInfo: PageInfo!
            edges: [UserPhoneNumberEdge]
        }
        "#,
        &["public"],
    );
    let schema = scoped(&builder, &["public"]);
    assert_eq!(interfaces(&schema, "UserPhoneNumberConnection"), ["PagedConnection"]);
    assert_eq!(interfaces(&schema, "UserPhoneNumberEdge"), ["ConnectionEdge"]);
}

#[test]
fn rejects_an_undeclared_scope_on_an_extension_that_adds_no_members() {
    let sdl = r#"type Query @scope(to: ["*"]) { greeting: String } extend type Query @scope(to: ["publik"])"#;
    let error = scope_error(sdl, &["public"]);
    assert!(error.contains("'publik' is not a valid scope name"), "{error}");
}

#[test]
fn rejects_a_scope_on_an_extension_that_the_base_does_not_declare() {
    let sdl = r#"type Query @scope(to: ["public"]) { greeting: String } extend type Query @scope(to: ["internal"])"#;
    let error = scope_error(sdl, &["public", "internal"]);
    assert!(error.contains("need to be defined in the root definition for type 'Query': [internal]"), "{error}");
}

#[test]
fn accepts_an_extension_that_adds_no_members_and_declares_no_scope() {
    let sdl = r#"type Query @scope(to: ["*"]) { greeting: String } extend type Query @resolver"#;
    assert_query_fields(&scoped(&scope_aware(sdl, &["public"]), &["public"]), &["greeting"], &[]);
}

/// Not covered upstream: the ways `@scope` itself can be wrong.
#[test]
fn rejects_malformed_scope_lists() {
    let error = |to: &str| scope_error(&format!("type Query @scope(to: {to}) {{ x: String }}"), &["public"]);
    assert!(error(r#"["public", "public"]"#).contains("specified more than once"));
    assert!(error(r#"["public", "*"]"#).contains("Cannot specify specific scopes and wildcard"));
    let repeated = r#"type Query @scope(to: ["public"]) @scope(to: ["public"]) { x: String }"#;
    assert!(scope_error(repeated, &["public"]).contains("should not be repeated"));
    let disjoint = r#"
        type Query @scope(to: ["public"]) { x: Other }
        type Other @scope(to: ["private"]) { x: String }
    "#;
    assert!(scope_error(disjoint, &["public", "private"]).contains("do not have any scopes in common"));
}
