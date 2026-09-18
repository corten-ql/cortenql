// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/ConvMemoTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 10
pub struct ConvMemoTest {

}

impl ConvMemoTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn documentation_example(&self) {
        let memo = ConvMemo::new();
        todo!("translate NamedFunction at Kotlin line 15");
        let conv = memo.build_if_absent("str2Int".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 34")).todo!("translate CallExpression at Kotlin line 35");
        assert_eq!(123, conv("123".to_owned()));
        assert_eq!("123".to_owned(), conv.invert(123));
    }

    pub fn build_if_absent_builds_non_cyclic_convs_without_finalization(&self) {
        let builder = ConvMemo::new();
        let conv = builder.todo!("translate CallExpression at Kotlin line 44");
        assert_roundtrip(conv, 1, 1);
    }

    pub fn build_if_absent_throws_when_building_unresolvable_cycles(&self) {
        let cb = ConvMemo::new();
        let err = todo!("translate CallExpression at Kotlin line 52");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 62") == true);
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 63") == true);
    }

    pub fn build_if_absent_builds_cyclic_convs(&self) {
        let cb = ConvMemo::new();
        todo!("translate NamedFunction at Kotlin line 70");
        let conv = mk_obj();
        cb.resolve_refs();
        let inp = map_of(todo!("translate BinaryExpression at Kotlin line 108"), todo!("translate BinaryExpression at Kotlin line 108"));
        let inp2 = conv.invert(conv(inp));
        assert_eq!(inp, inp2);
    }

    pub fn build_if_absent_memoizes_by_memo_key(&self) {
        let cb = ConvMemo::new();
        let c1 = cb.todo!("translate CallExpression at Kotlin line 118");
        let c2 = cb.todo!("translate CallExpression at Kotlin line 119");
        assert_same(c1, c2);
    }

    pub fn build_if_absent_cyclic_convs_throw_if_resolve_refs_is_not_called(&self) {
        let builder = ConvMemo::new();
        todo!("translate NamedFunction at Kotlin line 128");
        let conv = builder.todo!("translate CallExpression at Kotlin line 130");
        todo!("translate CallExpression at Kotlin line 136").todo!("translate CallExpression at Kotlin line 137");
        todo!("translate CallExpression at Kotlin line 140").todo!("translate CallExpression at Kotlin line 141");
    }

    pub fn build_if_absent_throws_when_called_after_resolve_refs(&self) {
        let builder = ConvMemo::new();
        builder.resolve_refs();
        todo!("translate CallExpression at Kotlin line 151").todo!("translate CallExpression at Kotlin line 153");
    }

    pub fn resolve_refs_throws_if_called_multiple_times(&self) {
        let builder = ConvMemo::new();
        builder.resolve_refs();
        todo!("translate CallExpression at Kotlin line 162").todo!("translate CallExpression at Kotlin line 164");
    }
}
