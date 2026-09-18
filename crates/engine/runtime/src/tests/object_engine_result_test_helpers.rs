// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/ObjectEngineResultTestHelpers.kt
use std::collections::{HashMap, HashSet};
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 9
pub fn object_engine_result(init: Inferred) -> ObjectEngineResultImpl {
    let builder = ObjectEngineResultBuilder::new();
    builder.init();
    return builder.build();
}

// Kotlin line 15
pub struct ObjectEngineResultBuilder {
    pub type_: Option<GraphQLObjectType>,
    pub data: HashMap<String, Option<KotlinAny>>,
}

impl ObjectEngineResultBuilder {
    pub fn new() -> Self {
        Self { type_: None, data: HashMap::new() }
    }

    pub fn build(&self) -> ObjectEngineResultImpl {
        let oer = ObjectEngineResultImpl::new_for_type(todo!("translate PostfixExpression at Kotlin line 23"));
        self.data.todo!("translate CallExpression at Kotlin line 24");
        return oer;
    }
}

// Kotlin line 40
pub async fn data_at_path(receiver: ObjectEngineResultImpl, path: ResultPath) -> Option<KotlinAny> {
    if path == ResultPath::root_path() {
        return self;
    };
    let mut current: Option<KotlinAny> = self;
    todo!("translate ForExpression at Kotlin line 45");
    return current;
}
