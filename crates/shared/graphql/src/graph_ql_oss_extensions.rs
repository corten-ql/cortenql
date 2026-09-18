// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/GraphQLOssExtensions.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub fn as_named_element(receiver: GraphQLType) -> Inferred { self.as_maybe_named_element().unwrap_or_else(|| todo!("map exception to Result at Kotlin line 11")) }

// Kotlin line 13
pub fn as_maybe_named_element(receiver: GraphQLType) -> Inferred { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 14").unwrap_or_else(|| todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 15")) }

// Kotlin line 17
pub fn all_children() -> Vec<Node<KotlinAny>> { todo!("property initialization at Kotlin line 17") }

// Kotlin line 25
pub fn all_children_of_type<T>(receiver: Node<KotlinAny>) -> Vec<T> { all_children.filter_is_instance() }

// Kotlin line 31
pub fn is_parent_field(receiver: GraphQLFieldDefinition) -> bool { has_applied_directive(DefaultSchemaFactory::default_directive::parent::directive_name) }
