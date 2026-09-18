// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/SortedArrayIdentifierTableTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 11
pub struct SortedArrayIdentifierTableTest {

}

impl SortedArrayIdentifierTableTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_returns_index_for_existing_key(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "cherry".to_owned()]);
        assert_eq!(0, table.get("apple".to_owned()));
        assert_eq!(1, table.get("banana".to_owned()));
        assert_eq!(2, table.get("cherry".to_owned()));
    }

    pub fn get_throws_no_such_element_exception_for_missing_key(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned()]);
        todo!("translate CallExpression at Kotlin line 23");
    }

    pub fn find_returns_index_for_existing_key(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "cherry".to_owned()]);
        assert_eq!(0, table.find("apple".to_owned()));
        assert_eq!(1, table.find("banana".to_owned()));
        assert_eq!(2, table.find("cherry".to_owned()));
    }

    pub fn find_returns_null_for_missing_key(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned()]);
        assert_null(table.find("orange".to_owned()));
    }

    pub fn key_at_returns_string_at_index(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["cherry".to_owned(), "apple".to_owned(), "banana".to_owned()]);
        assert_eq!("apple".to_owned(), table.key_at(0));
        assert_eq!("banana".to_owned(), table.key_at(1));
        assert_eq!("cherry".to_owned(), table.key_at(2));
    }

    pub fn key_at_throws_index_out_of_bounds_exception_for_invalid_index(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned()]);
        todo!("translate CallExpression at Kotlin line 54");
        todo!("translate CallExpression at Kotlin line 57");
    }

    pub fn size_returns_correct_count(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "cherry".to_owned()]);
        assert_eq!(3, table.len());
    }

    pub fn empty_table_has_size_zero(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec![]);
        assert_eq!(0, table.len());
    }

    pub fn single_element_table_works_correctly(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["only".to_owned()]);
        assert_eq!(1, table.len());
        assert_eq!(0, table.get("only".to_owned()));
        assert_eq!("only".to_owned(), table.key_at(0));
    }

    pub fn duplicates_are_deduplicated(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "apple".to_owned(), "banana".to_owned(), "apple".to_owned()]);
        assert_eq!(2, table.len());
        assert_eq!("apple".to_owned(), table.key_at(0));
        assert_eq!("banana".to_owned(), table.key_at(1));
    }

    pub fn lookup_returns_null_for_no_matches(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "cherry".to_owned()]);
        assert_null(table.lookup("xyz".to_owned()));
    }

    pub fn lookup_with_exact_match(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["app".to_owned(), "apple".to_owned(), "application".to_owned(), "banana".to_owned()]);
        let result = table.lookup("app".to_owned());
        assert_not_null(result);
        assert_eq!(0, todo!("translate PostfixExpression at Kotlin line 104").start);
        assert_eq!(3, result.end_exclusive);
        assert!(result.exact_match);
    }

    pub fn lookup_with_exact_match_single_result(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["app".to_owned(), "apple".to_owned(), "application".to_owned(), "banana".to_owned()]);
        let result = table.lookup("apple".to_owned());
        assert_not_null(result);
        assert_eq!(1, todo!("translate PostfixExpression at Kotlin line 115").start);
        assert_eq!(2, result.end_exclusive);
        assert!(result.exact_match);
    }

    pub fn lookup_with_prefix_match_but_no_exact_match(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["application".to_owned(), "applied".to_owned(), "apply".to_owned(), "banana".to_owned()]);
        let result = table.lookup("appl".to_owned());
        assert_not_null(result);
        assert_eq!(0, todo!("translate PostfixExpression at Kotlin line 125").start);
        assert_eq!(3, result.end_exclusive);
        assert_false(result.exact_match);
    }

    pub fn lookup_with_empty_prefix_matches_all(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["apple".to_owned(), "banana".to_owned(), "cherry".to_owned()]);
        let result = table.lookup("".to_owned());
        assert_not_null(result);
        assert_eq!(0, todo!("translate PostfixExpression at Kotlin line 135").start);
        assert_eq!(3, result.end_exclusive);
        assert_false(result.exact_match);
    }

    pub fn lookup_result_is_iterable(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["app".to_owned(), "apple".to_owned(), "application".to_owned(), "banana".to_owned()]);
        let result = table.lookup("app".to_owned());
        assert_not_null(result);
        let indices = todo!("translate PostfixExpression at Kotlin line 145").to_list();
        assert_eq!(vec![0, 1, 2], indices);
    }

    pub fn lookup_result_contains_works_correctly(&self) {
        let table = SortedArrayIdentifierTable::from_strings(vec!["app".to_owned(), "apple".to_owned(), "application".to_owned(), "banana".to_owned()]);
        let result = todo!("translate PostfixExpression at Kotlin line 152");
        assert!(result.contains(0));
        assert!(result.contains(1));
        assert!(result.contains(2));
        assert_false(result.contains(3));
        assert_false(result.contains(-1));
    }

    pub fn many_strings_preserves_order_and_lookup(&self) {
        let original = (1 ..= 100).todo!("translate CallExpression at Kotlin line 162");
        let table = SortedArrayIdentifierTable::from_strings(original);
        assert_eq!(100, table.len());
        let result = table.lookup("identifier_1".to_owned());
        assert_not_null(result);
        assert!(todo!("translate PostfixExpression at Kotlin line 170").exact_match);
        todo!("translate ForExpression at Kotlin line 173");
    }
}
