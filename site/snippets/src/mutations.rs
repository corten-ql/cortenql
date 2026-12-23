//! The page about mutations.
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;

mod generated {
    cortenql::schema!("schemas/mutations.graphqls");
}
use generated::{mutation, query, Mutation, Query, Review};

/// Stands for a database: the ISBN and the stars of each review.
#[derive(Default)]
struct Reviews(Mutex<Vec<(String, i32)>>);

#[resolver]
async fn average_stars(ctx: FieldContext<query::AverageStars>, reviews: &Reviews) -> FieldResult<query::AverageStars> {
    let isbn = ctx.arguments().isbn()?;
    let reviews = reviews.0.lock().unwrap();
    let stars: Vec<_> = reviews.iter().filter(|review| review.0 == isbn).map(|review| review.1).collect();
    Ok((!stars.is_empty()).then(|| f64::from(stars.iter().sum::<i32>()) / stars.len() as f64))
}

// ANCHOR: resolver
#[resolver]
async fn add_review(ctx: FieldContext<mutation::AddReview>, reviews: &Reviews) -> FieldResult<mutation::AddReview> {
    let input = ctx.arguments().input()?;
    let (isbn, stars) = (input.isbn()?, input.stars()?);
    if !(1..=5).contains(&stars) {
        return Err(Throwable::message("A review has 1 to 5 stars"));
    }
    reviews.0.lock().unwrap().push((isbn.clone(), stars));
    Review::builder(&ctx).isbn(isbn).stars(stars).build().map(Some)
}
// ANCHOR_END: resolver

// ANCHOR: nested
#[resolver]
async fn add_review_and_average(
    ctx: FieldContext<mutation::AddReviewAndAverage>,
) -> FieldResult<mutation::AddReviewAndAverage> {
    let input = ctx.arguments().input()?;
    let isbn = input.isbn()?;
    let add = "mutation ($input: ReviewInput!) { addReview(input: $input) { isbn } }";
    let added: Mutation = ctx.mutation(add, Variables::new().with("input", input)).await?;
    // Reads the result, so that a failure of `addReview` also fails this field.
    added.add_review_or_throw()?;

    let average = "query ($isbn: String!) { averageStars(isbn: $isbn) }";
    let result: Query = ctx.query(average, Variables::new().with("isbn", isbn)).await?;
    result.average_stars_or_throw()
}
// ANCHOR_END: nested

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let module = tenant_module!("reviews", Services::default().with(Arc::new(Reviews::default())))?;
    compose([Tenant::new(generated::SDL, module)])?.build().await
}
