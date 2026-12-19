//! The selections that a resolver requires can have variables, for arguments and for `@include` and
//! `@skip`.
use schema::*;
use viaduct::tenant_api::global_id::GlobalID;
use viaduct::tenant_api::input::NoArguments;
use viaduct::tenant_api::resolver::{FieldResolver, NodeResolver, Requirements, Variable, VariablesProvider};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext, VariablesContext};
use viaduct::tenant_api::variables::Variables;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::tenant_module::TenantModule;
use viaduct::tenant_runtime::{resolver, tenant_module};

/// The schema of this tutorial.
pub const SCHEMA: &str = include_str!("../schemas/variables.graphqls");
/// The Rust types that `build.rs` generates for the schema.
pub mod schema {
    include!(concat!(env!("OUT_DIR"), "/variables.rs"));
}

/// The tenant module of this tutorial.
pub fn module() -> Result<TenantModule> {
    tenant_module!("reviews")
}

struct UserNode;
#[resolver]
impl NodeResolver<User> for UserNode {
    async fn resolve(&self, ctx: NodeContext<User>) -> Result<User> {
        User::builder(&ctx).id(ctx.id().clone()).build()
    }
}
struct UserById;
#[resolver]
impl FieldResolver<query::User> for UserById {
    async fn resolve(&self, ctx: FieldContext<query::User>) -> Result<User> {
        ctx.node_ref(&GlobalID::new(ctx.arguments().id()?))
    }
}

struct AnonymousReviews;
#[resolver]
impl FieldResolver<user::AnonymousReviews> for AnonymousReviews {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    async fn resolve(&self, ctx: FieldContext<user::AnonymousReviews>) -> Result<Vec<String>> {
        let id = ctx.object_value().await?.id_or_throw()?;
        Ok(vec![format!("Bad! ({})", id.internal_id())])
    }
}
struct VerifiedReviews;
#[resolver]
impl FieldResolver<user::VerifiedReviews> for VerifiedReviews {
    async fn resolve(&self, _: FieldContext<user::VerifiedReviews>) -> Result<Vec<String>> {
        Ok(vec!["Great product!".into()])
    }
}

/// A variable with the value of an argument. Anonymous reviews are only resolved if needed.
struct Reviews;
#[resolver]
impl FieldResolver<user::Reviews> for Reviews {
    fn requires(&self) -> Requirements<UserReviewsArguments> {
        Requirements::object("anonymousReviews @include(if: $anonymous) verifiedReviews")
            .with_variable(Variable::from_argument("anonymous", "anonymous"))
    }
    async fn resolve(&self, ctx: FieldContext<user::Reviews>) -> Result<Vec<String>> {
        let user = ctx.object_value().await?;
        let mut reviews = vec![];
        if ctx.arguments().anonymous()? {
            reviews = user.anonymous_reviews_or_throw()?;
        }
        reviews.extend(user.verified_reviews_or_throw()?);
        Ok(reviews)
    }
}

struct Posts;
#[resolver]
impl FieldResolver<query::Posts> for Posts {
    async fn resolve(&self, ctx: FieldContext<query::Posts>) -> Result<Option<String>> {
        let arguments = ctx.arguments();
        Ok(Some(format!("Posts for {} with status {}", arguments.user_id()?, arguments.status()?)))
    }
}

/// Variables that a function computes from the arguments.
struct DashboardPosts;
#[resolver]
impl FieldResolver<query::DashboardPosts> for DashboardPosts {
    fn requires(&self) -> Requirements<QueryDashboardPostsArguments> {
        let types = ["user: String!", "status: String!"];
        let provider =
            VariablesProvider::new(&types, |ctx: VariablesContext<QueryDashboardPostsArguments>| async move {
                let (user, status) =
                    if ctx.arguments().user_type()? == "admin" { ("admin", "all") } else { ("guest", "published") };
                Ok(Variables::new().with("user", user.to_owned()).with("status", status.to_owned()))
            });
        Requirements::query("posts(userId: $user, status: $status)").with_variables_provider(provider)
    }
    async fn resolve(&self, ctx: FieldContext<query::DashboardPosts>) -> Result<Option<String>> {
        ctx.query_value().await?.posts()
    }
}
