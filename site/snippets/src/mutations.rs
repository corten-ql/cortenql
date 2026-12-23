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

struct AverageStars {
    reviews: Arc<Reviews>,
}

#[resolver]
#[inject(reviews)]
impl FieldResolver<query::AverageStars> for AverageStars {
    async fn resolve(&self, ctx: FieldContext<query::AverageStars>) -> Result<Option<f64>> {
        let isbn = ctx.arguments().isbn()?;
        let reviews = self.reviews.0.lock().unwrap();
        let stars: Vec<_> = reviews.iter().filter(|review| review.0 == isbn).map(|review| review.1).collect();
        Ok((!stars.is_empty()).then(|| f64::from(stars.iter().sum::<i32>()) / stars.len() as f64))
    }
}

// ANCHOR: resolver
struct AddReview {
    reviews: Arc<Reviews>,
}

#[resolver]
#[inject(reviews)]
impl FieldResolver<mutation::AddReview> for AddReview {
    async fn resolve(&self, ctx: FieldContext<mutation::AddReview>) -> Result<Option<Review>> {
        let input = ctx.arguments().input()?;
        let (isbn, stars) = (input.isbn()?, input.stars()?);
        if !(1..=5).contains(&stars) {
            return Err(Throwable::message("A review has 1 to 5 stars"));
        }
        self.reviews.0.lock().unwrap().push((isbn.clone(), stars));
        Review::builder(&ctx).isbn(isbn).stars(stars).build().map(Some)
    }
}
// ANCHOR_END: resolver

// ANCHOR: nested
struct AddReviewAndAverage;

#[resolver]
impl FieldResolver<mutation::AddReviewAndAverage> for AddReviewAndAverage {
    async fn resolve(&self, ctx: FieldContext<mutation::AddReviewAndAverage>) -> Result<Option<f64>> {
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
}
// ANCHOR_END: nested

/// The service of this page.
pub async fn service() -> Result<CortenQL> {
    let module = tenant_module!("reviews", Services::default().with(Arc::new(Reviews::default())))?;
    compose([Tenant::new(generated::SDL, module)])?.build().await
}
