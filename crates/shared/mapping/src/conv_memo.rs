// Draft only. Source core/shared/mapping/src/main/kotlin/viaduct/mapping/graphql/ConvMemo.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub struct ConvMemo {
    building: Inferred,
    refs: Inferred,
    convs: Inferred,
    finalized: bool,
}

impl ConvMemo {
    pub fn new() -> Self {
        Self { building: HashSet::new(), refs: vec![], convs: HashMap::new(), finalized: false }
    }

    pub fn build_if_absent<From, To>(&self, memo_key: String, fn_: Box<dyn Fn() -> Conv<From, To>>) -> Conv<From, To> {
        if self.finalized {
            todo!("map exception to Result at Kotlin line 90");
        };
        if todo!("translate BinaryExpression at Kotlin line 93") {
            let ref_ = ConvRef::new(memo_key);
            self.refs += ref_;
            return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 98");
        };
        if todo!("translate BinaryExpression at Kotlin line 101") {
            return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 104");
        };
        self.building += memo_key;
        let conv = fn_();
        todo!("translate CallExpression at Kotlin line 111");
        self.building -= memo_key;
        self.convs[memo_key] = conv;
        return conv;
    }

    pub fn resolve_refs(&self) {
        todo!("translate CallExpression at Kotlin line 128");
        self.finalized = true;
        self.refs.todo!("translate CallExpression at Kotlin line 131");
    }
}

pub struct ConvMemo_ConvRef {
    pub memo_key: String,
    pub inner: Option<Conv<Option<KotlinAny>, Option<KotlinAny>>>,
}

impl ConvMemo_ConvRef {
    pub fn new(memo_key: String) -> Self {
        Self { memo_key, inner: None }
    }

    pub fn invoke(&self, from: Option<KotlinAny>) -> Option<KotlinAny> { check_state().invoke(from) }

    pub fn invert(&self, to: Option<KotlinAny>) -> Option<KotlinAny> { check_state().invert(to) }

    pub fn inverse(&self) -> Conv<Option<KotlinAny>, Option<KotlinAny>> { check_state().inverse() }

    fn check_state(&self) -> Conv<Option<KotlinAny>, Option<KotlinAny>> { todo!("translate CallExpression at Kotlin line 65") }
}
