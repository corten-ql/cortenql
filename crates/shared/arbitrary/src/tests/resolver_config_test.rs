// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ResolverConfigTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 14
pub struct ResolverConfigTest {

}

impl ResolverConfigTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn field_resolver_output_selection_set_simple(&self) {
        let rc = ResolverConfigImpl::new("extend type Query { x:Int @resolver }".to_owned().as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 23")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 24")));
    }

    pub fn field_resolver_output_selection_set_excludes_nodes_with_resolvers(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 31").as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 43"), todo!("translate BinaryExpression at Kotlin line 44"), todo!("translate BinaryExpression at Kotlin line 45"), todo!("translate BinaryExpression at Kotlin line 48")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 50")));
    }

    pub fn field_resolver_output_selection_set_simple_cycle(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 57").as_viaduct_schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 61")), random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 66")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 67")));
    }

    pub fn field_resolver_output_selection_set_forked_cycle(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 74").as_viaduct_schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 79")), random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 85"), todo!("translate BinaryExpression at Kotlin line 86"), todo!("translate BinaryExpression at Kotlin line 87"), todo!("translate BinaryExpression at Kotlin line 88")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 90")));
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 95"), todo!("translate BinaryExpression at Kotlin line 96"), todo!("translate BinaryExpression at Kotlin line 97")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 99")));
    }

    pub fn undeclared_field_resolver_weight(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 105").as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 114")) + (todo!("translate BinaryExpression at Kotlin line 115")), random_source)::todo!("translate CallExpression at Kotlin line 117");
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 124")), random_source)::todo!("translate CallExpression at Kotlin line 126");
    }

    pub fn undeclared_field_resolver_weight_namespace_types(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 141").trim_margin().as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 154")) + (todo!("translate BinaryExpression at Kotlin line 155")), random_source)::todo!("translate CallExpression at Kotlin line 157");
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 164")), random_source)::todo!("translate CallExpression at Kotlin line 166");
    }

    pub fn parent_fields_are_excluded_from_generated_resolvers(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 185").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 193")), random_source);
        assert_false(todo!("translate BinaryExpression at Kotlin line 197"));
        assert!(todo!("translate BinaryExpression at Kotlin line 198"));
    }

    pub fn parent_fields_are_excluded_from_resolver_output_selection_sets(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 203").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 211")), random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 217"), todo!("translate BinaryExpression at Kotlin line 218"), todo!("translate BinaryExpression at Kotlin line 219")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 221")));
    }

    pub fn include_required_resolvers_default_includes_root_fields_when_undeclared_field_weight_is_zero(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 227").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 235")), random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 240"), todo!("translate BinaryExpression at Kotlin line 241"), todo!("translate BinaryExpression at Kotlin line 242")), rc.field_resolvers);
    }

    pub fn include_required_resolvers_root_fields(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 250").as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 259")), random_source)::todo!("translate CallExpression at Kotlin line 261");
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 268")), random_source)::todo!("translate CallExpression at Kotlin line 270");
    }

    pub fn node_resolver_output_selection_set_simple(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 285").as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 294")), rc.node_resolver_output_selection_set("Obj".to_owned()));
    }

    pub fn undeclared_node_resolver_weight(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 301").as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 310")), random_source)::todo!("translate CallExpression at Kotlin line 312");
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 319")), random_source)::todo!("translate CallExpression at Kotlin line 321");
    }

    pub fn plus_combines_field_and_node_resolvers(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 329").as_viaduct_schema;
        let rc1 = ResolverConfigImpl::new(schema, set_of(todo!("translate BinaryExpression at Kotlin line 334")), set_of("Foo".to_owned()));
        let rc2 = ResolverConfigImpl::new(schema, set_of(todo!("translate BinaryExpression at Kotlin line 335")), set_of("Bar".to_owned()));
        let combined = rc1.plus(rc2);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 339"), todo!("translate BinaryExpression at Kotlin line 339")), combined.field_resolvers);
        assert_eq!(set_of("Foo".to_owned(), "Bar".to_owned()), combined.node_resolvers);
    }

    pub fn plus_throws_if_schemas_differ(&self) {
        let schema1 = "extend type Query { x:Int @resolver }".to_owned().as_viaduct_schema;
        let schema2 = "extend type Query { x:Int @resolver }".to_owned().as_viaduct_schema;
        let rc1 = ResolverConfigImpl::new(schema1, HashSet::new(), HashSet::new());
        let rc2 = ResolverConfigImpl::new(schema2, HashSet::new(), HashSet::new());
        todo!("translate CallExpression at Kotlin line 350");
    }

    pub fn field_resolver_output_selection_set_throws_for_non_resolver_coord(&self) {
        let rc = ResolverConfigImpl::new("extend type Query { x:Int }".to_owned().as_viaduct_schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 357")), random_source);
        todo!("translate CallExpression at Kotlin line 360");
    }

    pub fn node_resolver_output_selection_set_throws_for_non_resolver_type(&self) {
        let rc = ResolverConfigImpl::new("type Foo implements Node { id:ID! }".to_owned().as_viaduct_schema, Config::default, random_source);
        todo!("translate CallExpression at Kotlin line 372");
    }

    pub fn node_resolver_output_selection_set_cycle(&self) {
        let rc = ResolverConfigImpl::new("type Obj implements Node @resolver { id:ID!, obj:Obj }".to_owned().as_viaduct_schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 381")), random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 386")), rc.node_resolver_output_selection_set("Obj".to_owned()));
    }

    pub fn node_resolver_output_selection_set_nested_composites(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 394").as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 405"), todo!("translate BinaryExpression at Kotlin line 406"), todo!("translate BinaryExpression at Kotlin line 407"), todo!("translate BinaryExpression at Kotlin line 408")), rc.node_resolver_output_selection_set("Obj".to_owned()));
    }

    pub fn node_resolver_output_selection_set_excludes_resolvers(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 417").as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 425")), rc.node_resolver_output_selection_set("Obj".to_owned()));
    }

    pub fn field_resolver_output_selection_set_interface_expansion(&self) {
        let rc = ResolverConfigImpl::new(todo!("translate StringTemplateExpression at Kotlin line 433").as_viaduct_schema, Config::default, random_source);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 445"), todo!("translate BinaryExpression at Kotlin line 446"), todo!("translate BinaryExpression at Kotlin line 447"), todo!("translate BinaryExpression at Kotlin line 448"), todo!("translate BinaryExpression at Kotlin line 449")), rc.field_resolver_output_selection_set(todo!("translate BinaryExpression at Kotlin line 451")));
    }

    pub fn factory_declared_resolver_directives(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 457").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 465")) + (todo!("translate BinaryExpression at Kotlin line 466")) + (todo!("translate BinaryExpression at Kotlin line 467")), random_source);
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 472")), rc.field_resolvers.to_string());
        assert_false(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 473")), rc.field_resolvers.to_string());
        assert_eq!(set_of("Foo".to_owned()), rc.node_resolvers);
    }

    pub fn factory_excludes_built_in_query_node_fields(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 480").as_viaduct_schema;
        let resolver_config = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 486")), random_source);
        assert_false(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 490")));
        assert_false(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 491")));
        assert!(resolver_config.field_resolvers.contains_all(set_of(todo!("translate BinaryExpression at Kotlin line 492"), todo!("translate BinaryExpression at Kotlin line 492"), todo!("translate BinaryExpression at Kotlin line 492"))));
    }

    pub fn factory_excludes_namespace_fields(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 497").as_viaduct_schema;
        let resolver_config = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 504")), random_source);
        assert_false(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 508")));
        assert_false(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 509")));
        assert!(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 510")));
        assert!(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 511")));
        assert!(resolver_config.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 512")));
    }

    pub fn factory_declared_resolver_directives_own_selectivity(&self) {
        let schema = EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 518").as_schema);
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 533")) + (todo!("translate BinaryExpression at Kotlin line 534")) + (todo!("translate BinaryExpression at Kotlin line 535")), random_source);
        assert!(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 539")));
        assert_false(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 540")));
        assert!(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 541")));
        assert_false(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 542")));
        todo!("translate CallExpression at Kotlin line 543");
    }

    pub fn factory_declared_resolver_directives_own_batching(&self) {
        let schema = EngineSchema::new(todo!("translate StringTemplateExpression at Kotlin line 551").as_schema);
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 566")) + (todo!("translate BinaryExpression at Kotlin line 567")) + (todo!("translate BinaryExpression at Kotlin line 568")), random_source);
        assert!(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 572")));
        assert_false(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 573")));
        assert!(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 574")));
        assert_false(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 575")));
        todo!("translate CallExpression at Kotlin line 576");
    }

    pub fn factory_generated_resolvers_sample_selective_resolver_weight(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 583").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 590")) + (todo!("translate BinaryExpression at Kotlin line 591")) + (todo!("translate BinaryExpression at Kotlin line 592")) + (todo!("translate BinaryExpression at Kotlin line 593")), random_source);
        assert!(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 597")));
    }

    pub fn factory_generated_resolvers_sample_batching_resolver_weight(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 602").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 609")) + (todo!("translate BinaryExpression at Kotlin line 610")) + (todo!("translate BinaryExpression at Kotlin line 611")) + (todo!("translate BinaryExpression at Kotlin line 612")), random_source);
        assert!(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 616")));
        assert!(rc.is_batching(todo!("translate BinaryExpression at Kotlin line 617")));
    }

    pub fn factory_field_breaker_makes_non_null_object_cycle_inhabited(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 622").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 630")) + (todo!("translate BinaryExpression at Kotlin line 631")), random_source);
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 635")), rc.field_resolvers.to_string());
        assert_false(rc.contains_uninhabited_resolvers());
    }

    pub fn factory_field_breaker_makes_non_null_node_cycle_inhabited_when_field_sampling_is_disabled(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 641").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 649")) + (todo!("translate BinaryExpression at Kotlin line 650")), random_source);
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 654")), rc.field_resolvers.to_string());
        assert_false(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 655")));
        assert_false(rc.contains_uninhabited_resolvers());
    }

    pub fn factory_cycle_mitigation_is_disabled_when_ensure_inhabited_resolver_graphs_is_false(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 661").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 668")), random_source);
        assert!(rc.contains_uninhabited_resolvers());
    }

    pub fn factory_field_breaker_makes_nullable_abstract_cycle_inhabited(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 677").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default, random_source);
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 690")), rc.field_resolvers.to_string());
        assert_false(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 691")));
        assert_false(rc.contains_uninhabited_resolvers());
    }

    pub fn factory_field_breaker_makes_nullable_fields_and_lists_inhabited(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 697").as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default, random_source);
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 711")), rc.field_resolvers.to_string());
        assert!(rc.field_resolvers.contains(todo!("translate BinaryExpression at Kotlin line 712")), rc.field_resolvers.to_string());
        assert_false(rc.contains_uninhabited_resolvers());
    }

    pub fn factory_field_breaker_makes_one_hard_recursive_edge_among_simple_fields_inhabited(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 718").as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 726")), random_source)::todo!("translate CallExpression at Kotlin line 728");
        ResolverConfigImpl::new(schema, Config::default, random_source)::todo!("translate CallExpression at Kotlin line 737");
    }

    pub fn factory_field_breaker_makes_chained_hard_edges_inhabited(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 744").as_viaduct_schema;
        ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 754")), random_source)::todo!("translate CallExpression at Kotlin line 756");
        ResolverConfigImpl::new(schema, Config::default, random_source)::todo!("translate CallExpression at Kotlin line 765");
    }

    pub fn factory_field_breaker_breaks_uninhabited_interface_cycles(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 772").trim_indent().as_viaduct_schema;
        let rc = ResolverConfigImpl::new(schema, Config::default + (todo!("translate BinaryExpression at Kotlin line 781")), RandomSource::seeded(1));
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 785"), todo!("translate BinaryExpression at Kotlin line 785")), rc.field_resolvers);
        assert_false(rc.is_selective(todo!("translate BinaryExpression at Kotlin line 786")));
        assert_false(rc.contains_uninhabited_resolvers());
    }
}
