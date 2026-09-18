// Draft only. Source core/service/api/src/main/kotlin/viaduct/service/api/spi/ErrorBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::stable_api::StableApi;
use vd_shared_graphql::source_location::SourceLocation;
use crate::graph_ql_error::GraphQLError;

// Kotlin line 7
pub struct ErrorBuilder {
    message: String,
    path: Option<Vec<KotlinAny>>,
    locations: Option<Vec<SourceLocation>>,
    extensions: HashMap<String, Option<KotlinAny>>,
}

impl ErrorBuilder {
    pub fn new() -> Self {
        Self { message: "".to_owned(), path: None, locations: None, extensions: HashMap::new() }
    }

    pub fn message(&self, message: String) -> ErrorBuilder {
        self.message = message;
        return self;
    }

    pub fn path(&self, path: Vec<KotlinAny>) -> ErrorBuilder {
        self.path = path;
        return self;
    }

    pub fn location(&self, location: SourceLocation) -> ErrorBuilder {
        self.locations = vec![location];
        return self;
    }

    pub fn locations(&self, locations: Vec<SourceLocation>) -> ErrorBuilder {
        self.locations = locations;
        return self;
    }

    pub fn extensions(&self, extensions: HashMap<String, Option<KotlinAny>>) -> ErrorBuilder {
        self.extensions.put_all(extensions);
        return self;
    }

    pub fn extension(&self, key: String, value: Option<KotlinAny>) -> ErrorBuilder {
        self.extensions[key] = value;
        return self;
    }

    pub fn build(&self) -> GraphQLError { GraphQLError::new(self.message, self.path, self.locations, self.extensions.to_map()) }
}

pub struct ErrorBuilder_Companion {

}

impl ErrorBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn new_error(&self) -> ErrorBuilder { ErrorBuilder::new() }

    pub fn new_error(&self, metadata: Metadata) -> ErrorBuilder { ErrorBuilder::new()::todo!("translate CallExpression at Kotlin line 85") }
}
