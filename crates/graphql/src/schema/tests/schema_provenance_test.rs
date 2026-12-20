use crate::schema::schema_provenance::SchemaProvenance;

#[test]
fn owner_and_generator_are_told_apart() {
    let parse = |path: &str| SchemaProvenance::parse(Some(path)).unwrap();
    let source = parse("cortenql/schema/plugin/dev.example.plugin/source/nested/directives.graphqls");
    assert_eq!(source.supplying_plugin(), Some("dev.example.plugin"));
    assert_eq!(source.tenant_module(), None);
    assert_eq!(source.relative_path, "nested/directives.graphqls");
    let generated = parse("cortenql/schema/module/catalog.types/generated/dev.example.generator/types.graphqls");
    assert_eq!(generated.owner.as_deref(), Some("catalog.types"));
    assert_eq!(generated.tenant_module().as_deref(), Some("catalog/types"));
    assert_eq!(generated.supplying_plugin(), Some("dev.example.generator"));
    assert_eq!(parse("cortenql/schema/application/source/common/query.graphqls").supplying_plugin(), None);
}

#[test]
fn malformed_paths_have_no_owner() {
    for path in [
        "schema/plugin/dev.plugin/source/legacy.graphqls",
        "cortenql/schema/plugin/id/source",
        "cortenql/schema/plugin/id/generated/file.graphqls",
        "cortenql/schema/plugin/id/source/../file.graphqls",
        "/cortenql/schema/plugin/id/source/file.graphqls",
        "cortenql/schema/module//source/file.graphqls",
    ] {
        assert_eq!(SchemaProvenance::parse(Some(path)), None, "{path}");
    }
    assert_eq!(SchemaProvenance::parse(None), None);
}

#[test]
fn directories_within_the_files_of_an_owner_do_not_change_the_owner() {
    let inner = "cortenql/schema/plugin/other/source/types.graphqls";
    let plugin = SchemaProvenance::parse(Some(&format!("cortenql/schema/plugin/good/source/{inner}"))).unwrap();
    assert_eq!(plugin.supplying_plugin(), Some("good"));
    assert_eq!(plugin.relative_path, inner);
    let module = format!("cortenql/schema/module/catalog/source/{inner}");
    assert_eq!(SchemaProvenance::supplying_plugin_of(Some(&module)), None);
}

#[test]
fn only_scalars_that_a_plugin_adds_are_plugin_scalars() {
    let plugin = Some("cortenql/schema/plugin/dev.plugin/source/types.graphqls");
    for name in [
        "ID",
        "String",
        "Int",
        "Float",
        "Boolean",
        "BackingData",
        "Date",
        "DateTime",
        "BigDecimal",
        "BigInteger",
        "Byte",
        "Short",
        "JSON",
        "Time",
        "Long",
    ] {
        assert!(!SchemaProvenance::is_plugin_scalar_name(name, plugin), "{name}");
    }
    assert!(SchemaProvenance::is_plugin_scalar_name("PluginValue", plugin));
    let module = Some("cortenql/schema/module/catalog/source/types.graphqls");
    assert!(!SchemaProvenance::is_plugin_scalar_name("PluginValue", module));
}
