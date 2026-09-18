// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/test/ResultStreamAssertionTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct ResultStreamAssertionTest {
    expected: String,
    initial: Inferred,
}

impl ResultStreamAssertionTest {
    pub fn new() -> Self {
        Self { expected: todo!("translate StringTemplateExpression at Kotlin line 7").trim_indent(), initial: map_of(todo!("translate BinaryExpression at Kotlin line 19"), todo!("translate BinaryExpression at Kotlin line 20"), todo!("translate BinaryExpression at Kotlin line 24")) }
    }

    fn update(&self, id: String, data: HashMap<String, Option<KotlinAny>>, has_next: bool) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 33"), todo!("translate BinaryExpression at Kotlin line 34"), todo!("translate BinaryExpression at Kotlin line 35")) }

    fn stream(&self) -> Inferred { vec![self.initial, update("a".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 41")), true), update("b".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 42")), false)] }

    pub fn allows_different_batching_sibling_order_pending_order_and_opaque_i_ds(&self) {
        stream().assert_json_stream(self.expected);
    }

    pub fn preserves_labeled_field_ownership_without_depending_on_i_ds(&self) {
        let swapped = stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 52");
        todo!("translate CallExpression at Kotlin line 56");
    }

    pub fn preserves_unlabeled_ownership_at_different_pending_paths(&self) {
        let expected_groups = todo!("translate StringTemplateExpression at Kotlin line 61").trim_indent();
        let initial_groups = self.initial + (todo!("translate BinaryExpression at Kotlin line 73"));
        todo!("translate NamedFunction at Kotlin line 79");
        delivered(false).assert_json_stream(expected_groups);
        todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn preserves_separate_unlabeled_groups_at_the_same_path(&self) {
        let anonymous_expected = self.expected.replace(", label: \"id\"".to_owned(), "".to_owned()).replace(", label: \"name\"".to_owned(), "".to_owned());
        let anonymous_initial = self.initial + (todo!("translate BinaryExpression at Kotlin line 106"));
        (vec![anonymous_initial] + stream().drop(1)).assert_json_stream(anonymous_expected);
        let combined = vec![anonymous_initial, map_of(todo!("translate BinaryExpression at Kotlin line 115"), todo!("translate BinaryExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 117"))];
        todo!("translate CallExpression at Kotlin line 120");
    }

    pub fn allows_declared_shared_fields_to_change_owners_after_a_group_fails(&self) {
        let expected_shared = todo!("translate StringTemplateExpression at Kotlin line 125").trim_indent();
        let alternative = vec![self.initial, map_of(todo!("translate BinaryExpression at Kotlin line 138"), todo!("translate BinaryExpression at Kotlin line 139"), todo!("translate BinaryExpression at Kotlin line 143"))];
        todo!("translate CallExpression at Kotlin line 146");
        alternative.assert_json_stream(expected_shared, map_of(todo!("translate BinaryExpression at Kotlin line 147")));
    }

    pub fn limits_shared_data_and_errors_to_declared_owners(&self) {
        let expected_shared = todo!("translate StringTemplateExpression at Kotlin line 152").trim_indent();
        let initial_groups = self.initial + (todo!("translate BinaryExpression at Kotlin line 166"));
        let shared_fields = map_of(todo!("translate BinaryExpression at Kotlin line 168"));
        todo!("translate NamedFunction at Kotlin line 170");
        delivered("B".to_owned(), "B".to_owned()).assert_json_stream(expected_shared, shared_fields);
        todo!("translate CallExpression at Kotlin line 194");
        todo!("translate CallExpression at Kotlin line 195");
    }

    pub fn matches_anonymous_shared_owners_consistently_across_fields(&self) {
        let expected_shared = todo!("translate StringTemplateExpression at Kotlin line 200").trim_indent();
        let shared_fields = map_of(todo!("translate BinaryExpression at Kotlin line 211"), todo!("translate BinaryExpression at Kotlin line 212"), todo!("translate BinaryExpression at Kotlin line 213"));
        todo!("translate NamedFunction at Kotlin line 216");
        delivered(map_of(todo!("translate BinaryExpression at Kotlin line 225"), todo!("translate BinaryExpression at Kotlin line 225")), map_of(todo!("translate BinaryExpression at Kotlin line 225")), HashMap::new()).assert_json_stream(expected_shared, shared_fields);
        todo!("translate CallExpression at Kotlin line 227");
    }

    pub fn rejects_invalid_shared_field_declarations(&self) {
        vec![map_of(todo!("translate BinaryExpression at Kotlin line 236")), map_of(todo!("translate BinaryExpression at Kotlin line 237")), map_of(todo!("translate BinaryExpression at Kotlin line 238"))].todo!("translate CallExpression at Kotlin line 239");
    }

    pub fn preserves_labeled_ownership_of_empty_containers(&self) {
        todo!("translate ForExpression at Kotlin line 246");
    }

    pub fn enforces_explicit_delivery_dependencies_without_ordering_other_siblings(&self) {
        stream().assert_json_stream(self.expected, vec![todo!("translate BinaryExpression at Kotlin line 273")]);
        todo!("translate CallExpression at Kotlin line 274");
    }

    pub fn standard_responses_still_compare_data_exactly(&self) {
        vec![map_of(todo!("translate BinaryExpression at Kotlin line 281"))].assert_json_stream(todo!("translate StringTemplateExpression at Kotlin line 281"));
        todo!("translate CallExpression at Kotlin line 282");
        todo!("translate CallExpression at Kotlin line 285");
    }

    pub fn distinguishes_standard_and_incremental_response_modes(&self) {
        let standard = map_of(todo!("translate BinaryExpression at Kotlin line 290"));
        let incremental = standard + (todo!("translate BinaryExpression at Kotlin line 291"));
        vec![incremental].assert_json_stream(todo!("translate StringTemplateExpression at Kotlin line 292"));
        todo!("translate CallExpression at Kotlin line 293");
        todo!("translate CallExpression at Kotlin line 294");
    }

    pub fn allows_an_object_patch_to_be_split_at_an_existing_path(&self) {
        vec![map_of(todo!("translate BinaryExpression at Kotlin line 300"), todo!("translate BinaryExpression at Kotlin line 300"), todo!("translate BinaryExpression at Kotlin line 300")), map_of(todo!("translate BinaryExpression at Kotlin line 301"), todo!("translate BinaryExpression at Kotlin line 301")), map_of(todo!("translate BinaryExpression at Kotlin line 303"), todo!("translate BinaryExpression at Kotlin line 304"), todo!("translate BinaryExpression at Kotlin line 305"))].assert_json_stream(todo!("translate StringTemplateExpression at Kotlin line 308"));
    }

    pub fn rejects_unannounced_completed_or_reused_i_ds(&self) {
        vec![stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 318"), stream() + update("b".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 319")), false), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 320"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 321"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 322")].todo!("translate CallExpression at Kotlin line 323");
    }

    pub fn rejects_duplicate_missing_extra_or_incorrect_field_delivery(&self) {
        vec![stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 329"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 330"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 331"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 332"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 333")].todo!("translate CallExpression at Kotlin line 334");
    }

    pub fn rejects_invalid_has_next_unfinished_i_ds_and_results_after_termination(&self) {
        vec![stream().drop_last(1), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 341"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 342"), stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 343"), stream() + map_of(todo!("translate BinaryExpression at Kotlin line 344"))].todo!("translate CallExpression at Kotlin line 345");
    }

    pub fn rejects_patches_before_their_parent_data_and_announcements_at_nonexistent_or_null_paths(&self) {
        let root_initial = self.initial + (todo!("translate BinaryExpression at Kotlin line 350"));
        todo!("translate CallExpression at Kotlin line 351");
        let null_initial = self.initial + (todo!("translate BinaryExpression at Kotlin line 352"));
        todo!("translate CallExpression at Kotlin line 353");
        let patch_before_parent = stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 354");
        todo!("translate CallExpression at Kotlin line 357");
    }

    pub fn preserves_labels_initial_announcements_and_list_order(&self) {
        let wrong_label = self.initial + (todo!("translate BinaryExpression at Kotlin line 363"));
        todo!("translate CallExpression at Kotlin line 368");
        todo!("translate CallExpression at Kotlin line 369");
        let later_announcement = stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 372");
        todo!("translate CallExpression at Kotlin line 376");
    }

    pub fn error_path_matching_preserves_count_location_and_nonempty_messages(&self) {
        let error = map_of(todo!("translate BinaryExpression at Kotlin line 381"), todo!("translate BinaryExpression at Kotlin line 381"));
        let with_error = stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 382");
        let expected_error = self.expected.replace("{id: \"1\", data: {name: \"Luke\"}}".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 385"));
        with_error.assert_json_stream(expected_error, StreamErrorComparison::paths);
        with_error.assert_json_stream(expected_error.replace("original wording".to_owned(), "wording can change".to_owned()));
        todo!("translate CallExpression at Kotlin line 388");
        vec![error + (todo!("translate BinaryExpression at Kotlin line 390")), error + (todo!("translate BinaryExpression at Kotlin line 391"))].todo!("translate CallExpression at Kotlin line 392");
        let completion_error = stream().to_mutable_list().todo!("translate CallExpression at Kotlin line 398");
        todo!("translate CallExpression at Kotlin line 401");
        let duplicate_error = with_error.to_mutable_list().todo!("translate CallExpression at Kotlin line 402");
        todo!("translate CallExpression at Kotlin line 405");
    }
}
