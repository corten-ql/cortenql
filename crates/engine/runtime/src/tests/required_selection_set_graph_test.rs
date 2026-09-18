// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionSetGraphTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub struct RequiredSelectionSetGraphTest {

}

impl RequiredSelectionSetGraphTest {
    pub fn new() -> Self {
        Self {  }
    }

    fn assert_error_path(&self, expected_path: String) {
        assert_eq!(expected_path.to_list(), self.path.to_list());
    }

    pub fn valid_empty_graph(&self) {
        todo!("translate CallExpression at Kotlin line 16");
    }

    pub fn valid_single_resolver_with_no_dependencies(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 22"), HashSet::new());
        todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn valid_resolver_depends_on_sibling(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 29"), set_of(todo!("translate BinaryExpression at Kotlin line 29")));
        todo!("translate CallExpression at Kotlin line 30");
    }

    pub fn valid_chained_resolvers_with_no_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 36"), set_of(todo!("translate BinaryExpression at Kotlin line 36")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 37"), set_of(todo!("translate BinaryExpression at Kotlin line 37")));
        todo!("translate CallExpression at Kotlin line 38");
    }

    pub fn valid_field_checker_references_self(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 45"), set_of(todo!("translate BinaryExpression at Kotlin line 45")));
        todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn valid_two_field_checkers_mutually_select_each_other(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 53"), set_of(todo!("translate BinaryExpression at Kotlin line 53")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 54"), set_of(todo!("translate BinaryExpression at Kotlin line 54")));
        todo!("translate CallExpression at Kotlin line 55");
    }

    pub fn valid_mixed_field_checker_and_resolver_with_no_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 61"), set_of(todo!("translate BinaryExpression at Kotlin line 61")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 62"), set_of(todo!("translate BinaryExpression at Kotlin line 62")));
        todo!("translate CallExpression at Kotlin line 63");
    }

    pub fn valid_resolver_selecting_type_coord_without_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 70"), set_of(todo!("translate BinaryExpression at Kotlin line 70"), todo!("translate BinaryExpression at Kotlin line 70")));
        todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn valid_type_checker_coord_produces_no_edges_from_checker_node(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 78"), set_of(todo!("translate BinaryExpression at Kotlin line 78")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 79"), set_of(todo!("translate BinaryExpression at Kotlin line 79")));
        todo!("translate CallExpression at Kotlin line 80");
    }

    pub fn valid_multiple_rs_ses_for_same_coordinate(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 86"), set_of(todo!("translate BinaryExpression at Kotlin line 86")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 87"), set_of(todo!("translate BinaryExpression at Kotlin line 87")));
        todo!("translate CallExpression at Kotlin line 88");
    }

    pub fn valid_duplicate_registrations_with_chained_resolver(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 94"), set_of(todo!("translate BinaryExpression at Kotlin line 94")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 95"), set_of(todo!("translate BinaryExpression at Kotlin line 95")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 96"), set_of(todo!("translate BinaryExpression at Kotlin line 96")));
        todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn valid_different_selections_for_same_coordinate(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 103"), set_of(todo!("translate BinaryExpression at Kotlin line 103")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 104"), set_of(todo!("translate BinaryExpression at Kotlin line 104"), todo!("translate BinaryExpression at Kotlin line 104")));
        todo!("translate CallExpression at Kotlin line 105");
    }

    pub fn valid_multiple_coordinates_each_with_duplicate_registrations(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 111"), set_of(todo!("translate BinaryExpression at Kotlin line 111")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 112"), set_of(todo!("translate BinaryExpression at Kotlin line 112")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 113"), set_of(todo!("translate BinaryExpression at Kotlin line 113")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 114"), set_of(todo!("translate BinaryExpression at Kotlin line 114")));
        todo!("translate CallExpression at Kotlin line 115");
    }

    pub fn valid_field_checker_references_self_with_resolver_at_same_coordinate(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 121"), set_of(todo!("translate BinaryExpression at Kotlin line 121")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 122"), set_of(todo!("translate BinaryExpression at Kotlin line 122")));
        todo!("translate CallExpression at Kotlin line 123");
    }

    pub fn valid_checker_with_multiple_selected_coordinates(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 129"), set_of(todo!("translate BinaryExpression at Kotlin line 129"), todo!("translate BinaryExpression at Kotlin line 129")));
        todo!("translate CallExpression at Kotlin line 130");
    }

    pub fn valid_multiple_checkers_for_same_coordinate(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 136"), set_of(todo!("translate BinaryExpression at Kotlin line 136")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 137"), set_of(todo!("translate BinaryExpression at Kotlin line 137")));
        todo!("translate CallExpression at Kotlin line 138");
    }

    pub fn valid_checker_and_resolver_on_independent_coordinates(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 144"), set_of(todo!("translate BinaryExpression at Kotlin line 144")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 145"), set_of(todo!("translate BinaryExpression at Kotlin line 145")));
        todo!("translate CallExpression at Kotlin line 146");
    }

    pub fn invalid_self_loop(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 152"), set_of(todo!("translate BinaryExpression at Kotlin line 152")));
        todo!("translate CallExpression at Kotlin line 153");
    }

    pub fn invalid_two_node_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 159"), set_of(todo!("translate BinaryExpression at Kotlin line 159")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 160"), set_of(todo!("translate BinaryExpression at Kotlin line 160")));
        todo!("translate CallExpression at Kotlin line 161");
    }

    pub fn invalid_three_node_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 167"), set_of(todo!("translate BinaryExpression at Kotlin line 167")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 168"), set_of(todo!("translate BinaryExpression at Kotlin line 168")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 169"), set_of(todo!("translate BinaryExpression at Kotlin line 169")));
        todo!("translate CallExpression at Kotlin line 170");
    }

    pub fn invalid_checker_resolver_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 176"), set_of(todo!("translate BinaryExpression at Kotlin line 176")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 177"), set_of(todo!("translate BinaryExpression at Kotlin line 177")));
        todo!("translate CallExpression at Kotlin line 178");
    }

    pub fn invalid_cycle_through_type_checker(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 185"), set_of(todo!("translate BinaryExpression at Kotlin line 185")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 186"), set_of(todo!("translate BinaryExpression at Kotlin line 186")));
        todo!("translate CallExpression at Kotlin line 187");
    }

    pub fn invalid_multiple_rs_ses_for_same_coordinate_with_cycle_in_one(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 193"), set_of(todo!("translate BinaryExpression at Kotlin line 193")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 194"), set_of(todo!("translate BinaryExpression at Kotlin line 194")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 195"), set_of(todo!("translate BinaryExpression at Kotlin line 195")));
        todo!("translate CallExpression at Kotlin line 196");
    }

    pub fn error_path_two_node_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 202"), set_of(todo!("translate BinaryExpression at Kotlin line 202")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 203"), set_of(todo!("translate BinaryExpression at Kotlin line 203")));
        let err = todo!("translate CallExpression at Kotlin line 204");
        err.assert_error_path("Subject.x".to_owned(), "Subject.y".to_owned(), "Subject.x".to_owned());
    }

    pub fn error_path_cross_type_cycle(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 214"), set_of(todo!("translate BinaryExpression at Kotlin line 214"), todo!("translate BinaryExpression at Kotlin line 214")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 215"), set_of(todo!("translate BinaryExpression at Kotlin line 215"), todo!("translate BinaryExpression at Kotlin line 215")));
        let err = todo!("translate CallExpression at Kotlin line 216");
        err.assert_error_path("Foo.x".to_owned(), "Bar.x".to_owned(), "Foo.x".to_owned());
    }

    pub fn error_path_longer_cycle_path_includes_all_intermediate_nodes(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 223"), set_of(todo!("translate BinaryExpression at Kotlin line 223")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 224"), set_of(todo!("translate BinaryExpression at Kotlin line 224")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 225"), set_of(todo!("translate BinaryExpression at Kotlin line 225")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 226"), set_of(todo!("translate BinaryExpression at Kotlin line 226")));
        let err = todo!("translate CallExpression at Kotlin line 227");
        err.assert_error_path("T.a".to_owned(), "T.b".to_owned(), "T.c".to_owned(), "T.d".to_owned(), "T.a".to_owned());
    }

    pub fn error_path_cycle_through_type_checker_uses_type_name_only(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 234"), set_of(todo!("translate BinaryExpression at Kotlin line 234")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 235"), set_of(todo!("translate BinaryExpression at Kotlin line 235")));
        let err = todo!("translate CallExpression at Kotlin line 236");
        err.assert_error_path("T.x".to_owned(), "T".to_owned(), "T.x".to_owned());
    }

    pub fn get_blocked_coordinates_empty_graph_resolver_always_blocks_self(&self) {
        let graph = RequiredSelectionSetGraph::new();
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 243"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 245"), "Resolver should always block selecting its own coordinate".to_owned());
    }

    pub fn get_blocked_coordinates_empty_graph_checker_blocks_nothing(&self) {
        let graph = RequiredSelectionSetGraph::new();
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 253"), true);
        assert!(blocked.is_empty(), "Checker with no graph should have no blocked coordinates".to_owned());
    }

    pub fn get_blocked_coordinates_resolver_blocks_predecessor_resolver(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 263"), set_of(todo!("translate BinaryExpression at Kotlin line 263")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 265"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 267"), "resolver(Subject, y) should block selecting (Subject, x) since resolver(Subject, x) selects (Subject, y)".to_owned());
        assert!(todo!("translate BinaryExpression at Kotlin line 270"));
    }

    pub fn get_blocked_coordinates_checker_blocks_resolver_predecessor(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 276"), set_of(todo!("translate BinaryExpression at Kotlin line 276")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 278"), true);
        assert!(todo!("translate BinaryExpression at Kotlin line 280"), "checker(Subject, y) should block (Subject, x) since resolver(Subject, x) selects Subject.y (a checker dependency)".to_owned());
    }

    pub fn get_blocked_coordinates_resolver_blocks_type_traversal_that_creates_cycle_via_type_checker(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 288"), set_of(todo!("translate BinaryExpression at Kotlin line 288")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 289"), set_of(todo!("translate BinaryExpression at Kotlin line 289")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 291"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 293"), "resolver(Subject, x) should block type traversal into Subject since ".to_owned() + "checker(Subject, null) can reach resolver(Subject, x)".to_owned());
    }

    pub fn get_blocked_coordinates_checker_does_not_block_checker_ancestor_at_field_coord(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 304"), set_of(todo!("translate BinaryExpression at Kotlin line 304")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 306"), true);
        assert!(todo!("translate BinaryExpression at Kotlin line 308"), "checker(T, y) should not block (T, x) since checker(T, x) only has edges to resolvers".to_owned());
    }

    pub fn get_blocked_coordinates_checker_does_not_block_type_coords(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 316"), set_of(todo!("translate BinaryExpression at Kotlin line 316")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 318"), true);
        assert!(todo!("translate BinaryExpression at Kotlin line 320"), "Checker should never block type coordinates".to_owned());
    }

    pub fn get_blocked_coordinates_new_checker_blocked_by_resolver_that_selects_coord_with_existing_checker(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 331"), set_of(todo!("translate BinaryExpression at Kotlin line 331")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 332"), set_of(todo!("translate BinaryExpression at Kotlin line 332")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 334"), true);
        assert!(todo!("translate BinaryExpression at Kotlin line 336"), "resolver(T, a) reaches checker(T, b) via abstract edge, so (T, a) should be blocked".to_owned());
    }

    pub fn get_blocked_coordinates_transitive_ancestors_are_blocked(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 344"), set_of(todo!("translate BinaryExpression at Kotlin line 344")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 345"), set_of(todo!("translate BinaryExpression at Kotlin line 345")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 347"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 348"));
        assert!(todo!("translate BinaryExpression at Kotlin line 349"));
        assert!(todo!("translate BinaryExpression at Kotlin line 350"));
    }

    pub fn get_blocked_coordinates_type_checker_coord_itself_is_blocked_as_type_coord_for_resolvers(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 356"), set_of(todo!("translate BinaryExpression at Kotlin line 356")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 357"), set_of(todo!("translate BinaryExpression at Kotlin line 357")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 359"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 360"));
    }

    pub fn get_blocked_coordinates_type_checker_target_blocks_nothing(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 366"), set_of(todo!("translate BinaryExpression at Kotlin line 366")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 368"), true);
        assert!(blocked.is_empty(), "A type checker should never have blocked coordinates since type coords produce no edges".to_owned());
    }

    pub fn get_blocked_coordinates_multiple_rs_ses_for_same_coord_unioned_in_abstract_graph(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 378"), set_of(todo!("translate BinaryExpression at Kotlin line 378")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 379"), set_of(todo!("translate BinaryExpression at Kotlin line 379")));
        let blocked_for_b = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 381"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 383"), "(T, a) should be blocked for resolver(T, b) since one RSS for resolver(T, a) selects (T, b)".to_owned());
        let blocked_for_c = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 386"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 388"), "(T, a) should be blocked for resolver(T, c) since another RSS for resolver(T, a) selects (T, c)".to_owned());
    }

    pub fn get_blocked_coordinates_mixed_field_and_type_coord_ancestors_blocked_simultaneously(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 396"), set_of(todo!("translate BinaryExpression at Kotlin line 396")));
        graph.add_checker_node(todo!("translate BinaryExpression at Kotlin line 397"), set_of(todo!("translate BinaryExpression at Kotlin line 397")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 399"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 401"), "(T, x) should be blocked: resolver(T, x) selects (T, y) [field coord ancestor]".to_owned());
        assert!(todo!("translate BinaryExpression at Kotlin line 405"), "(T, null) should be blocked: checker(T, null) selects (T, y) [type coord ancestor]".to_owned());
    }

    pub fn get_blocked_coordinates_blocked_coord_causes_cycle_when_registered(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 413"), set_of(todo!("translate BinaryExpression at Kotlin line 413")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 414"), set_of(todo!("translate BinaryExpression at Kotlin line 414")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 416"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 417"));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 419"), set_of(todo!("translate BinaryExpression at Kotlin line 419")));
        todo!("translate CallExpression at Kotlin line 420");
    }

    pub fn get_blocked_coordinates_unblocked_coord_is_safe_to_register(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 426"), set_of(todo!("translate BinaryExpression at Kotlin line 426")));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 427"), set_of(todo!("translate BinaryExpression at Kotlin line 427")));
        let blocked = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 429"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 431"));
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 434"), set_of(todo!("translate BinaryExpression at Kotlin line 434")));
        todo!("translate CallExpression at Kotlin line 435");
    }

    pub fn get_blocked_coordinates_results_update_after_adding_new_nodes(&self) {
        let graph = RequiredSelectionSetGraph::new();
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 441"), set_of(todo!("translate BinaryExpression at Kotlin line 441")));
        let blocked_before = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 444"), false);
        assert_eq!(set_of(todo!("translate BinaryExpression at Kotlin line 445")), blocked_before);
        graph.add_resolver_node(todo!("translate BinaryExpression at Kotlin line 448"), set_of(todo!("translate BinaryExpression at Kotlin line 448")));
        let blocked_after = graph.get_blocked_coordinates(todo!("translate BinaryExpression at Kotlin line 450"), false);
        assert!(todo!("translate BinaryExpression at Kotlin line 452"), "After adding resolver(T, b) -> (T, c), resolver(T, a) should be a transitive ancestor of (T, c)".to_owned());
        assert!(todo!("translate BinaryExpression at Kotlin line 455"));
        assert!(todo!("translate BinaryExpression at Kotlin line 456"));
    }
}
