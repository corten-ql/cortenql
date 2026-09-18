// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/connections/KotlinConnectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::offset_cursor::OffsetCursor;

// Kotlin line 10
pub struct KotlinConnectionsContractTest {

}

impl KotlinConnectionsContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinConnectionsContractTest_PostsResolver {

}

impl KotlinConnectionsContractTest_PostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::Builder::new(ctx)::total_count(ALL_POSTS.len())::todo!("translate CallExpression at Kotlin line 18")::build() }
}

pub struct KotlinConnectionsContractTest_PagedPostsResolver {

}

impl KotlinConnectionsContractTest_PagedPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection {
        let offset_limit = if ctx.arguments.requires_total_count_for_offset_limit() {
            ctx.arguments.to_offset_limit(ALL_POSTS.len());
        } else {
            ctx.arguments.to_offset_limit();
        };
        let fetched = ALL_POSTS::drop(offset_limit.offset)::take(offset_limit.limit + 1);
        let has_next_page = fetched.len() > offset_limit.limit;
        return PostConnection::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 41")::build();
    }
}

pub struct KotlinConnectionsContractTest_RankedPostsResolver {

}

impl KotlinConnectionsContractTest_RankedPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection {
        let last = ctx.arguments.last.unwrap_or_else(|| 20);
        let before_offset = todo!("translate SafeQualifiedExpression at Kotlin line 57").unwrap_or_else(|| ALL_POSTS.len());
        let start_offset = max_of(0, before_offset - last);
        let page = ALL_POSTS::drop(start_offset)::take(min_of(last, before_offset));
        let edges = page.todo!("translate CallExpression at Kotlin line 60");
        return PostConnection::Builder::new(ctx)::from_edges(edges, start_offset + page.len() < ALL_POSTS.len(), start_offset > 0)::build();
    }
}

pub struct KotlinConnectionsContractTest_FirstOnlyPostsResolver {

}

impl KotlinConnectionsContractTest_FirstOnlyPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 81")::build() }
}

pub struct KotlinConnectionsContractTest_LastOnlyPostsResolver {

}

impl KotlinConnectionsContractTest_LastOnlyPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 91")::build() }
}

pub struct KotlinConnectionsContractTest_SparsePostsResolver {

}

impl KotlinConnectionsContractTest_SparsePostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 103")::build() }
}

pub struct KotlinConnectionsContractTest_UnpagedPostsResolver {

}

impl KotlinConnectionsContractTest_UnpagedPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::todo!("translate CallExpression at Kotlin line 114") }
}

pub struct KotlinConnectionsContractTest_FilteredPostsResolver {

}

impl KotlinConnectionsContractTest_FilteredPostsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PostConnection { PostConnection::Builder::new(ctx)::total_count(0)::from_edges(vec![])::build() }
}
