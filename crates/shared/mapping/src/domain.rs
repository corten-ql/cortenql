// Draft only. Source core/shared/mapping/src/main/kotlin/viaduct/mapping/graphql/Domain.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Domain<ObjectType> {
    fn conv(&self) -> Conv<ObjectType, Object>;
    fn mapper_to<T>(&self, target: Domain<T>) -> Conv<ObjectType, T> { todo!("translate BinaryExpression at Kotlin line 23") }
}
