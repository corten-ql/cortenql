//! The selections that a resolver requires can have variables, for arguments and for `@include` and
//! `@skip`.
use cortenql::prelude::*;
use schema::*;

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

#[resolver]
async fn user_node(ctx: NodeContext<User>) -> NodeResult<User> {
    User::builder(&ctx).id(ctx.id().clone()).build()
}
#[resolver]
async fn user_by_id(ctx: FieldContext<query::User>) -> FieldResult<query::User> {
    ctx.node_ref(&GlobalID::new(ctx.arguments().id()?))
}

#[resolver(object = "id")]
async fn anonymous_reviews(ctx: FieldContext<user::AnonymousReviews>) -> FieldResult<user::AnonymousReviews> {
    let id = ctx.object_value().await?.id_or_throw()?;
    Ok(vec![format!("Bad! ({})", id.internal_id())])
}
#[resolver]
async fn verified_reviews(_: FieldContext<user::VerifiedReviews>) -> FieldResult<user::VerifiedReviews> {
    Ok(vec!["Great product!".into()])
}

/// A variable with the value of an argument. Anonymous reviews are only resolved if needed.
#[resolver(
    object = "anonymousReviews @include(if: $anonymous) verifiedReviews",
    variables(anonymous = argument("anonymous")),
)]
async fn reviews(ctx: FieldContext<user::Reviews>) -> FieldResult<user::Reviews> {
    let user = ctx.object_value().await?;
    let mut reviews = vec![];
    if ctx.arguments().anonymous()? {
        reviews = user.anonymous_reviews_or_throw()?;
    }
    reviews.extend(user.verified_reviews_or_throw()?);
    Ok(reviews)
}

#[resolver]
async fn posts(ctx: FieldContext<query::Posts>) -> FieldResult<query::Posts> {
    let arguments = ctx.arguments();
    Ok(Some(format!("Posts for {} with status {}", arguments.user_id()?, arguments.status()?)))
}

/// Variables that a function computes from the arguments.
#[resolver(
    query = "posts(userId: $user, status: $status)",
    variables(user = computed("String!"), status = computed("String!")),
    provider = dashboard_variables,
)]
async fn dashboard_posts(ctx: FieldContext<query::DashboardPosts>) -> FieldResult<query::DashboardPosts> {
    ctx.query_value().await?.posts()
}
async fn dashboard_variables(ctx: VariablesContext<QueryDashboardPostsArguments>) -> Result<Variables> {
    let (user, status) =
        if ctx.arguments().user_type()? == "admin" { ("admin", "all") } else { ("guest", "published") };
    Ok(Variables::new().with("user", user.to_owned()).with("status", status.to_owned()))
}
