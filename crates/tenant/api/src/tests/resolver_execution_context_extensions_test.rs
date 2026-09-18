// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/context/ResolverExecutionContextExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::type_::Type;
use crate::node_object::NodeObject;

// Kotlin line 15
pub struct DummyNode {

}

impl DummyNode {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct DummyNode_Reflection {
    pub name: String,
    pub kcls: KClass<DummyNode>,
}

impl DummyNode_Reflection {
    pub fn new() -> Self {
        Self { name: "DummyNode".to_owned(), kcls: todo!("translate ClassLiteralExpression at Kotlin line 22") }
    }
}

// Kotlin line 26
pub struct NoReflectionNode {

}

impl NoReflectionNode {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 29
pub struct ResolverExecutionContextExtensionsTest {

}

impl ResolverExecutionContextExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ref_t_forwards_to_ctx_with_type_from_nested_reflection(&self) {
        let ctx = mockk();
        let gid = mockk();
        let returned = DummyNode::new();
        let type_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 38");
        todo!("translate BinaryExpression at Kotlin line 39");
        let result = ctx.ref_("42".to_owned());
        assert_same(returned, result, "Extension should return the value from ctx.ref(GlobalID).".to_owned());
        assert_same(DummyNode::reflection, type_slot.captured, "Extension must resolve the nested object Reflection and pass it as Type<T>.".to_owned());
    }

    pub fn global_id_for_t_builds_global_id_using_generated_type(&self) {
        let ctx = mockk();
        let gid = mockk();
        let type_slot = slot();
        todo!("translate BinaryExpression at Kotlin line 57");
        let result: GlobalID<DummyNode> = ctx.global_id_for("abc".to_owned());
        assert_same(gid, result, "Should return the GlobalID produced by ExecutionContext.globalIDFor(Type, localId).".to_owned());
        assert_same(DummyNode::reflection, type_slot.captured, "Must pass the Type<T> obtained from the nested Reflection object.".to_owned());
    }

    pub fn ref_t_throws_a_descriptive_error_when_no_nested_reflection_exists(&self) {
        let ctx = mockk();
        let ex = todo!("translate CallExpression at Kotlin line 73");
        let message = ex.message.unwrap_or_else(|| "".to_owned());
        assert!(message.contains("Reflection".to_owned()) || message.contains("No nested".to_owned()), "Exception message should mention missing nested `Reflection`.".to_owned());
        assert!(message.contains(todo!("translate ClassLiteralExpression at Kotlin line 83").java.name) || message.contains(todo!("translate ClassLiteralExpression at Kotlin line 84").simple_name.unwrap_or_else(|| "".to_owned())), "Exception message should mention the offending class.".to_owned());
    }

    pub fn ref_t_reuses_the_same_type_instance_across_calls_singleton_reflection(&self) {
        let ctx = mockk();
        let gid1 = mockk();
        let gid2 = mockk();
        let ret1 = DummyNode::new();
        let ret2 = DummyNode::new();
        let type_slot1 = slot();
        let type_slot2 = slot();
        todo!("translate BinaryExpression at Kotlin line 100");
        todo!("translate BinaryExpression at Kotlin line 101");
        todo!("translate BinaryExpression at Kotlin line 103");
        todo!("translate BinaryExpression at Kotlin line 104");
        let r1 = ctx.ref_("1".to_owned());
        let r2 = ctx.ref_("2".to_owned());
        assert_same(ret1, r1);
        assert_same(ret2, r2);
        assert_same(type_slot1.captured, type_slot2.captured, "Both calls should use the same Type<T> instance (Reflection is a Kotlin object).".to_owned());
        assert_same(DummyNode::reflection, type_slot1.captured, "The shared instance must be the nested `Reflection` object.".to_owned());
    }
}
