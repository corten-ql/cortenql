// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/GraphQLError.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use vd_shared_graphql::source_location::SourceLocation;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct GraphQLError {
    pub message: String,
    pub path: Option<Vec<KotlinAny>>,
    pub locations: Option<Vec<SourceLocation>>,
    pub extensions: HashMap<String, Option<KotlinAny>>,
}

impl GraphQLError {
    pub fn new(message: String, path: Option<Vec<KotlinAny>>, locations: Option<Vec<SourceLocation>>, extensions: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { message, path, locations, extensions }
    }
}
