// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ErrorAccumulator.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct ErrorAccumulator {
    errors: Inferred,
}

impl ErrorAccumulator {
    pub fn new() -> Self {
        Self { errors: ConcurrentHashMap::new() }
    }

    pub fn is_empty(&self) -> bool { self.errors.is_empty() }

    pub fn add(&self, error: GraphQLError) {
        let path_string = path_string(error.path);
        self.errors.put_if_absent(path_string, error);
    }

    pub fn add_all(&self, errors: Vec<GraphQLError>) {
        todo!("translate ForExpression at Kotlin line 21");
    }

    fn path_string(&self, parts: Vec<KotlinAny>) -> String { todo!("translate CallExpression at Kotlin line 27") }

    pub fn plus_assign(&self, error: GraphQLError) -> Inferred { add(error) }

    pub fn plus_assign(&self, errors: Vec<GraphQLError>) -> Inferred { add_all(errors) }

    pub fn to_list(&self) -> Vec<GraphQLError> { self.errors.to_list().todo!("translate CallExpression at Kotlin line 44").todo!("translate CallExpression at Kotlin line 45") }
}
