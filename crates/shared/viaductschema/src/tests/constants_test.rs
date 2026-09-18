// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/ConstantsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 8
pub struct ConstantsTest {

}

impl ConstantsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn is_bit_set_function_correctly_identifies_set_bits(&self) {
        let word1 = 0b1000;
        assert!(word1.is_bit_set(0b1000));
        assert_false(word1.is_bit_set(0b0100));
        let word2 = 0b1010;
        assert!(word2.is_bit_set(0b1000));
        assert!(word2.is_bit_set(0b0010));
        assert_false(word2.is_bit_set(0b0100));
    }

    pub fn is_bit_set_with_multiple_bits_in_mask_checks_single_bit(&self) {
        let word = 0b1111;
        assert!(word.is_bit_set(0b1000));
        assert!(word.is_bit_set(0b0100));
        assert!(word.is_bit_set(0b0010));
        assert!(word.is_bit_set(0b0001));
    }

    pub fn is_bit_set_with_zero_word(&self) {
        let word = 0b0000;
        assert_false(word.is_bit_set(0b1000));
        assert_false(word.is_bit_set(0b0100));
        assert_false(word.is_bit_set(0b0010));
        assert_false(word.is_bit_set(0b0001));
    }

    pub fn extract_function_retrieves_field_values_from_packed_words(&self) {
        let word1 = 0b0001_1100_0000;
        assert_eq!(7, word1.extract(0b0001_1100_0000));
        let word2 = 0b0001_0100;
        assert_eq!(5, word2.extract(0b0001_1100));
    }

    pub fn extract_function_with_single_bit_field(&self) {
        let word = 0b1000;
        assert_eq!(1, word.extract(0b1000));
        let word2 = 0b0100;
        assert_eq!(1, word2.extract(0b0100));
    }

    pub fn extract_function_with_zero_field_value(&self) {
        let word = 0b0000_0000;
        assert_eq!(0, word.extract(0b1111_0000));
    }

    pub fn extract_function_with_full_field_value(&self) {
        let word = 0b1111_0000;
        assert_eq!(15, word.extract(0b1111_0000));
    }

    pub fn directive_info_encoding_and_decoding_repeatable_flag(&self) {
        let word = DirectiveInfo::repeatable_bit;
        let info = DirectiveInfo::new(word);
        assert!(info.is_repeatable());
    }

    pub fn directive_info_encoding_and_decoding_has_args_flag(&self) {
        let word = DirectiveInfo::has_args_bit;
        let info = DirectiveInfo::new(word);
        assert!(info.has_args());
    }

    pub fn directive_info_with_no_flags_set(&self) {
        let word = 0;
        let info = DirectiveInfo::new(word);
        assert_false(info.is_repeatable());
        assert_false(info.has_args());
    }

    pub fn ref_plus_has_next_flag_encoding(&self) {
        let with_next = InputLikeFieldRefPlus::new(42, false, false, true);
        assert!(with_next.has_next());
        let without_next = InputLikeFieldRefPlus::new(42, false, false, false);
        assert_false(without_next.has_next());
    }

    pub fn ref_plus_has_default_value_flag_encoding(&self) {
        let with_default = InputLikeFieldRefPlus::new(42, false, true, false);
        assert!(with_default.has_default_value());
        let without_default = InputLikeFieldRefPlus::new(42, false, false, false);
        assert_false(without_default.has_default_value());
    }

    pub fn ref_plus_get_index_extracts_name_index(&self) {
        let ref_plus = InputLikeFieldRefPlus::new(123, false, false, false);
        assert_eq!(123, ref_plus.get_index());
    }

    pub fn ref_plus_for_definition_encoding(&self) {
        let ref_plus = DefinitionRefPlus::new(456, true);
        assert_eq!(456, ref_plus.get_index());
        assert!(ref_plus.has_implemented_types());
    }

    pub fn ref_plus_for_definition_without_implemented_types(&self) {
        let ref_plus = DefinitionRefPlus::new(789, false);
        assert_eq!(789, ref_plus.get_index());
        assert_false(ref_plus.has_implemented_types());
    }
}
