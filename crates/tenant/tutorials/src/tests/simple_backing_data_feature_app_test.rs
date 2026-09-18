// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial04/SimpleBackingDataFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 12
pub struct SimpleBackingDataFeatureAppTest {

}

impl SimpleBackingDataFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn backing_data_enables_multiple_fields_to_share_expensive_reviews_service_call(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent()).todo!("translate CallExpression at Kotlin line 177");
    }

    pub fn individual_review_fields_can_be_queried_independently(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 192").trim_indent()).todo!("translate CallExpression at Kotlin line 199");
    }

    pub fn main_database_fields_work_independently_of_reviews_data(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 211").trim_indent()).todo!("translate CallExpression at Kotlin line 219");
    }
}

pub struct SimpleBackingDataFeatureAppTest_UserNodeResolver {

}

impl SimpleBackingDataFeatureAppTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let user_data = todo!("translate WhenExpression at Kotlin line 72");
        return User::Builder::new(ctx)::id(ctx.id)::name(user_data.first)::email(user_data.second)::build();
    }
}

pub struct SimpleBackingDataFeatureAppTest_UserQueryResolver {

}

impl SimpleBackingDataFeatureAppTest_UserQueryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return ctx.ref_(ctx.global_id_for(User::reflection, ctx.arguments.id));
    }
}

pub struct SimpleBackingDataFeatureAppTest_UserReviewsDataResolver {

}

impl SimpleBackingDataFeatureAppTest_UserReviewsDataResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> UserReviewsData {
        let user_id = ctx.get_object_value().get_id_or_throw().internal_id;
        println!(format!("EXPENSIVE OPERATION: Fetching reviews data for {}", user_id));
        return todo!("translate WhenExpression at Kotlin line 119");
    }
}

pub struct SimpleBackingDataFeatureAppTest_UserAverageStarsResolver {

}

impl SimpleBackingDataFeatureAppTest_UserAverageStarsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> f64 {
        let reviews_data = ctx.get_object_value().get("reviewsData".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 141"));
        return reviews_data.average_rating;
    }
}

pub struct SimpleBackingDataFeatureAppTest_UserReviewsCountResolver {

}

impl SimpleBackingDataFeatureAppTest_UserReviewsCountResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 {
        let reviews_data = ctx.get_object_value().get("reviewsData".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 159"));
        return reviews_data.total_reviews;
    }
}

pub struct SimpleBackingDataFeatureAppTest_Companion {
    pub mock_user_123_reviews: Inferred,
    pub mock_user_456_reviews: Inferred,
}

impl SimpleBackingDataFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { mock_user_123_reviews: UserReviewsData::new(4.2, 127), mock_user_456_reviews: UserReviewsData::new(3.8, 43) }
    }
}

// Kotlin line 263
#[derive(Debug, Clone, PartialEq)]
pub struct UserReviewsData {
    pub average_rating: f64,
    pub total_reviews: i32,
}

impl UserReviewsData {
    pub fn new(average_rating: f64, total_reviews: i32) -> Self {
        Self { average_rating, total_reviews }
    }
}
