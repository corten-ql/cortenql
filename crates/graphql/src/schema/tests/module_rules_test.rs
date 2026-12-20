use super::{assert_errors, schema_of_files, validate, Expected};
use crate::schema::validation::module_rules::{
    is_in_module, module_of, ApplicationOnlyDefinitionsRule, CrossModuleExtensionFieldsResolverRule,
    NoCrossModuleInputExtensionsRule, PageInfoLocationRule, MODULE_PATH_PREFIX,
};
use crate::schema::validation::ValidationRule;

const APPLICATION: &str = "application/types.graphqls";
const MODULE_A: &str = "partition/modulea/graphql/types.graphqls";
const MODULE_A_TOO: &str = "partition/modulea/graphql/more.graphqls";
const MODULE_B: &str = "partition/moduleb/graphql/types.graphqls";

fn prefix() -> String {
    MODULE_PATH_PREFIX.into()
}
fn check(rule: impl ValidationRule + 'static, files: &[(&str, &str)], expected: &[Expected<'_>]) {
    assert_errors(&validate(rule, &schema_of_files(files)), expected, &format!("{files:?}"));
}

#[test]
fn modules_are_found_in_paths_with_any_separator() {
    for (path, module) in [
        ("central-schema\\partition\\mymodule\\graphql\\nested\\schema.graphqls", Some("mymodule")),
        ("central-schema/partition/mymodule/graphql/schema.graphqls", Some("mymodule")),
        ("central-schema/partition\\mymodule/graphql\\schema.graphqls", Some("mymodule")),
        ("central-schema\\application\\graphql\\schema.graphqls", None),
        ("cortenql/schema/module/catalog.types/source/partition/a.graphqls", Some("catalog/types")),
        ("cortenql/schema/application/source/common/partition/x/a.graphqls", None),
    ] {
        assert_eq!(module_of(Some(path), MODULE_PATH_PREFIX).as_deref(), module, "{path}");
        assert_eq!(is_in_module(Some(path), MODULE_PATH_PREFIX), module.is_some(), "{path}");
    }
    assert_eq!(module_of(None, MODULE_PATH_PREFIX), None);
    assert!(!is_in_module(None, MODULE_PATH_PREFIX));
}

#[test]
fn modules_may_not_define_directives_and_scalars() {
    let rule = || ApplicationOnlyDefinitionsRule { module_path_prefix: prefix() };
    let sdl = "directive @auth on FIELD_DEFINITION  scalar TestScalar";
    let both: [Expected; 2] =
        [("DIRECTIVE_DEFINED_IN_MODULE", &["@auth"]), ("SCALAR_DEFINED_IN_MODULE", &["TestScalar"])];
    check(rule(), &[(APPLICATION, sdl)], &[]);
    check(rule(), &[(MODULE_A, sdl)], &both);
    check(rule(), &[("cortenql/schema/module/catalog/source/a.graphqls", sdl)], &both);
    check(rule(), &[("cortenql/schema/module/catalog/generated/dev.plugin/a.graphqls", sdl)], &[]);
    check(ApplicationOnlyDefinitionsRule { module_path_prefix: "other/".into() }, &[(MODULE_A, sdl)], &[]);
    let errors = validate(rule(), &schema_of_files(&[(MODULE_A, sdl)]));
    assert!(errors.iter().all(|error| error.location.source_name.as_deref() == Some(MODULE_A)));
}

#[test]
fn fields_that_other_modules_add_need_a_resolver() {
    let resolver = (APPLICATION, "directive @resolver on FIELD_DEFINITION");
    let object = "type MyObject { id: String }";
    let extension = "extend type MyObject { score: Int tag: String @resolver other: Int }";
    let code = "CROSS_MODULE_EXTENSION_FIELD_MISSING_RESOLVER";
    let across: [Expected; 2] =
        [(code, &["MyObject.score", "moduleb", "@resolver"]), (code, &["MyObject.other", "moduleb"])];
    for (base, added, expected) in
        [(MODULE_A, MODULE_B, &across[..]), (MODULE_A, MODULE_A_TOO, &[]), (APPLICATION, APPLICATION, &[])]
    {
        let rule = CrossModuleExtensionFieldsResolverRule { module_path_prefix: prefix() };
        check(rule, &[resolver, (base, object), (added, extension)], expected);
    }
}

#[test]
fn enums_and_inputs_are_extended_where_they_are_defined() {
    let base = "enum MyStatus { ACTIVE }  input MyInput { name: String }  type MyObject { a: Int }";
    let extension = "extend enum MyStatus { PENDING }  extend input MyInput { tags: String }
        extend type MyObject { b: Int }";
    let code = "CROSS_MODULE_INPUT_EXTENSION";
    let across: [Expected; 2] =
        [(code, &["enum", "MyStatus", "modulea", "moduleb"]), (code, &["input", "MyInput", "modulea", "moduleb"])];
    let code = "APPBASE_INPUT_EXTENSION";
    let of_application: [Expected; 2] = [
        (code, &["enum", "MyStatus", "modulea", "schemabase"]),
        (code, &["input", "MyInput", "modulea", "schemabase"]),
    ];
    for (defined, extended, expected) in [
        (MODULE_A, MODULE_A_TOO, &[][..]),
        (APPLICATION, APPLICATION, &[]),
        (MODULE_A, APPLICATION, &[]),
        (MODULE_A, MODULE_B, &across),
        (APPLICATION, MODULE_A, &of_application),
    ] {
        let rule = NoCrossModuleInputExtensionsRule { module_path_prefix: prefix() };
        check(rule, &[(defined, base), (extended, extension)], expected);
    }
}

#[test]
fn page_info_is_not_in_a_module() {
    let sdl = "type PageInfo { hasNextPage: Boolean! }";
    let rule = || PageInfoLocationRule { module_path_prefix: prefix() };
    check(rule(), &[(APPLICATION, sdl)], &[]);
    check(rule(), &[(MODULE_A, "type Other { a: Int }")], &[]);
    check(rule(), &[(MODULE_A, sdl)], &[("PAGE_INFO_DEFINED_IN_MODULE", &["modulea", "schemabase"])]);
}
