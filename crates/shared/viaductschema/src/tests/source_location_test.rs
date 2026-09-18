// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/SourceLocationTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct SourceLocationTest {

}

impl SourceLocationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn smoke_test_multi_source_reader_with_and_without_source_locations(&self) {
        let sdl_with_source = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Color { RED, GREEN }".to_owned(), "color.graphql".to_owned())];
        let sdl_without_source = "enum Size { SMALL, LARGE }".to_owned();
        assert_round_trip(sdl_with_source, sdl_without_source);
    }

    pub fn single_source_with_regular_filename(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Status { ACTIVE, INACTIVE }".to_owned(), "status.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn multiple_different_sources(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("scalar DateTime".to_owned(), "datetime.graphql".to_owned()), Pair::new("enum Priority { LOW, HIGH }".to_owned(), "priority.graphql".to_owned()), Pair::new("scalar UUID".to_owned(), "uuid.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn empty_string_source_name(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Flag { ON, OFF }".to_owned(), "".to_owned()), Pair::new("scalar Timestamp".to_owned(), "timestamp.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn unicode_filename_with_japanese_characters(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Color { RED, BLUE, GREEN }".to_owned(), "日本語.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn unicode_filename_with_emojis(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Mood { HAPPY, SAD }".to_owned(), "emojis🎉🚀.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn unicode_filename_with_french_accents(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum State { CREATED, MODIFIED }".to_owned(), "schéma-français.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn mixed_unicode_filenames_from_multiple_languages(&self) {
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("scalar DateTime".to_owned(), "时间-日期.graphql".to_owned()), Pair::new("enum Status { OK }".to_owned(), "статус.graphql".to_owned()), Pair::new("scalar JSON".to_owned(), "données.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn mixed_null_and_non_null_locations(&self) {
        let sdl_with_source = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Level { DEBUG, INFO }".to_owned(), "level.graphql".to_owned())];
        let sdl_without_source = todo!("translate StringTemplateExpression at Kotlin line 105").trim_indent();
        assert_round_trip(sdl_with_source, sdl_without_source);
    }

    pub fn empty_string_and_non_empty_sources_mixed(&self) {
        let sdl_with_source = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Phase { ALPHA, BETA }".to_owned(), "".to_owned()), Pair::new("enum Stage { DEV, PROD }".to_owned(), "stage.graphql".to_owned())];
        assert_round_trip(sdl_with_source);
    }

    pub fn all_types_from_same_source(&self) {
        let sdl = vec![Pair::new(todo!("translate StringTemplateExpression at Kotlin line 127").trim_indent(), "schema.graphql".to_owned())];
        assert_round_trip(sdl);
    }

    pub fn long_unicode_filename(&self) {
        let long_filename = "这是一个非常长的文件名包含各种字符🌟αβγδ.graphql".to_owned();
        let sdl = vec![Pair::new(builtins, "builtins.graphql".to_owned()), Pair::new("enum Test { A, B }".to_owned(), long_filename)];
        assert_round_trip(sdl);
    }

    pub fn extensions_without_source_locations(&self) {
        let sdl = todo!("translate StringTemplateExpression at Kotlin line 153").trim_indent();
        assert_round_trip(sdl);
    }
}
