// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/fieldbatch/KotlinFieldBatchResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 18
pub struct KotlinFieldBatchResolverContractTest {

}

impl KotlinFieldBatchResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

// REVIEW excluded engine selector:     pub fn batch_error_entries_preserve_hard_read_failures_and_healthy_siblings_on_both_engines(&self, engine2: bool) {
        todo!("translate CallExpression at Kotlin line 24");
        let result = execute("{ items(count: 3) { id listField { id } } }".to_owned(), ReadOutcome);
        let items = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 31");
        assert_eq!(vec!["item-1".to_owned(), "item-2".to_owned(), "item-3".to_owned()], items.todo!("translate CallExpression at Kotlin line 33"));
        assert_not_null(items[0]["listField".to_owned()]);
        assert_not_null(items[1]["listField".to_owned()]);
        assert_null(items[2]["listField".to_owned()]);
        assert_eq!(1, result.errors.len());
        let error = result.errors.single();
        assert_eq!(vec!["items".to_owned(), 2, "listField".to_owned()], error.path);
        assert!(error.message.contains("item failed".to_owned()));
        assert_false(error.message.contains("EngineErrorDataReadException".to_owned()));
        assert_false(error.extensions["isFrameworkError".to_owned()].to_string() == "true".to_owned());
    }
}

pub struct KotlinFieldBatchResolverContractTest_ReadOutcome {

}

impl KotlinFieldBatchResolverContractTest_ReadOutcome {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinFieldBatchResolverContractTest_Item_OutcomeFieldResolver {

}

impl KotlinFieldBatchResolverContractTest_Item_OutcomeFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<Option<String>>> {
        if contexts.todo!("translate CallExpression at Kotlin line 48") { todo!("map exception to Result at Kotlin line 48") };
        return contexts.todo!("translate CallExpression at Kotlin line 49");
    }
}

pub struct KotlinFieldBatchResolverContractTest_Query_ItemsResolver {

}

impl KotlinFieldBatchResolverContractTest_Query_ItemsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Item> {
        let count = ctx.arguments.count.unwrap_or_else(|| 2);
        return (1 ..= count).todo!("translate CallExpression at Kotlin line 63");
    }
}

pub struct KotlinFieldBatchResolverContractTest_Item_BatchedFieldResolver {

}

impl KotlinFieldBatchResolverContractTest_Item_BatchedFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<String>> {
        return contexts.todo!("translate CallExpression at Kotlin line 74");
    }
}

pub struct KotlinFieldBatchResolverContractTest_Item_ListFieldResolver {

}

impl KotlinFieldBatchResolverContractTest_Item_ListFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> Vec<FieldValue<Vec<Item>>> {
        return contexts.todo!("translate CallExpression at Kotlin line 86");
    }
}
