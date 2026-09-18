// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/ConnectionArgumentsSupport.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 5
pub struct ConnectionArgumentsSupport {

}

impl ConnectionArgumentsSupport {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validate_forward(&self, first: Option<i32>, after: Option<String>) {
        todo!("translate SafeQualifiedExpression at Kotlin line 29");
        todo!("translate SafeQualifiedExpression at Kotlin line 30");
    }

    pub fn forward_offset_limit(&self, first: Option<i32>, after: Option<String>, default_page_size: i32) -> OffsetBounds {
        validate_forward(first, after);
        let after_offset = todo!("translate SafeQualifiedExpression at Kotlin line 44").unwrap_or_else(|| 0);
        let page_size = first.unwrap_or_else(|| default_page_size);
        return OffsetBounds::new(after_offset, page_size);
    }

    pub fn validate_backward(&self, last: Option<i32>, before: Option<String>) {
        todo!("translate SafeQualifiedExpression at Kotlin line 55");
        todo!("translate SafeQualifiedExpression at Kotlin line 56");
    }

    pub fn backward_requires_total_count(&self, before: Option<String>) -> bool { before == None }

    pub fn backward_offset_limit(&self, last: Option<i32>, before: Option<String>, default_page_size: i32) -> OffsetBounds {
        validate_backward(last, before);
        let page_size = last.unwrap_or_else(|| default_page_size);
        let before_offset = todo!("translate SafeQualifiedExpression at Kotlin line 69").unwrap_or_else(|| return OffsetBounds::new(-page_size, page_size));
        let calculated_offset = max_of(0, before_offset - page_size);
        let adjusted_limit = min_of(page_size, before_offset);
        return OffsetBounds::new(calculated_offset, adjusted_limit);
    }

    pub fn backward_offset_limit(&self, last: Option<i32>, before: Option<String>, total_count: i32, default_page_size: i32) -> OffsetBounds {
        validate_backward(last, before);
        todo!("translate CallExpression at Kotlin line 83");
        let before_offset = todo!("translate SafeQualifiedExpression at Kotlin line 84");
        if before_offset != None { return backward_offset_limit(last, before, default_page_size) };
        let page_size = last.unwrap_or_else(|| default_page_size);
        let calculated_offset = max_of(0, total_count - page_size);
        let adjusted_limit = min_of(page_size, total_count);
        return OffsetBounds::new(calculated_offset, adjusted_limit);
    }

    fn is_forward(&self, first: Option<i32>, after: Option<String>) -> Inferred { first != None || after != None }

    fn is_backward(&self, last: Option<i32>, before: Option<String>) -> Inferred { last != None || before != None }

    pub fn validate_multidirectional(&self, first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>) {
        validate_forward(first, after);
        validate_backward(last, before);
        if is_forward(first, after) && is_backward(last, before) {
            todo!("map exception to Result at Kotlin line 113");
        };
    }

    pub fn multidirectional_requires_total_count(&self, first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>) -> bool { todo!("translate WhenExpression at Kotlin line 125") }

    pub fn multidirectional_offset_limit(&self, first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>, default_page_size: i32) -> OffsetBounds {
        validate_multidirectional(first, after, last, before);
        return todo!("translate WhenExpression at Kotlin line 143");
    }

    pub fn multidirectional_offset_limit(&self, first: Option<i32>, after: Option<String>, last: Option<i32>, before: Option<String>, total_count: i32, default_page_size: i32) -> OffsetBounds {
        validate_multidirectional(first, after, last, before);
        todo!("translate CallExpression at Kotlin line 159");
        return todo!("translate WhenExpression at Kotlin line 160");
    }

    fn forward_offset_limit_no_validate(&self, first: Option<i32>, after: Option<String>, default_page_size: i32) -> OffsetBounds {
        let after_offset = todo!("translate SafeQualifiedExpression at Kotlin line 173").unwrap_or_else(|| 0);
        return OffsetBounds::new(after_offset, first.unwrap_or_else(|| default_page_size));
    }

    fn backward_offset_limit_no_validate(&self, last: Option<i32>, before: Option<String>, default_page_size: i32) -> OffsetBounds {
        let page_size = last.unwrap_or_else(|| default_page_size);
        let before_offset = todo!("translate SafeQualifiedExpression at Kotlin line 183").unwrap_or_else(|| return OffsetBounds::new(-page_size, page_size));
        return OffsetBounds::new(max_of(0, before_offset - page_size), min_of(page_size, before_offset));
    }

    fn backward_offset_limit_no_validate(&self, last: Option<i32>, before: Option<String>, total_count: i32, default_page_size: i32) -> OffsetBounds {
        let before_offset = todo!("translate SafeQualifiedExpression at Kotlin line 194");
        if before_offset != None { return backward_offset_limit_no_validate(last, before, default_page_size) };
        let page_size = last.unwrap_or_else(|| default_page_size);
        return OffsetBounds::new(max_of(0, total_count - page_size), min_of(page_size, total_count));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionArgumentsSupport_OffsetBounds {
    pub offset: i32,
    pub limit: i32,
}

impl ConnectionArgumentsSupport_OffsetBounds {
    pub fn new(offset: i32, limit: i32) -> Self {
        Self { offset, limit }
    }
}
