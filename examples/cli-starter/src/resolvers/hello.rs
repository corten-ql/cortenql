//! Ten resolvers that say hello.
use viaduct::tenant_api::resolver::FieldResolver;
use viaduct::tenant_api::resolver_context::FieldContext;
use viaduct::tenant_api::Result;
use viaduct::tenant_runtime::resolver;

use crate::schema::query;

struct Hello1;
#[resolver]
impl FieldResolver<query::Hello1> for Hello1 {
    async fn resolve(&self, _: FieldContext<query::Hello1>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello2;
#[resolver]
impl FieldResolver<query::Hello2> for Hello2 {
    async fn resolve(&self, _: FieldContext<query::Hello2>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello3;
#[resolver]
impl FieldResolver<query::Hello3> for Hello3 {
    async fn resolve(&self, _: FieldContext<query::Hello3>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello4;
#[resolver]
impl FieldResolver<query::Hello4> for Hello4 {
    async fn resolve(&self, _: FieldContext<query::Hello4>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello5;
#[resolver]
impl FieldResolver<query::Hello5> for Hello5 {
    async fn resolve(&self, _: FieldContext<query::Hello5>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello6;
#[resolver]
impl FieldResolver<query::Hello6> for Hello6 {
    async fn resolve(&self, _: FieldContext<query::Hello6>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello7;
#[resolver]
impl FieldResolver<query::Hello7> for Hello7 {
    async fn resolve(&self, _: FieldContext<query::Hello7>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello8;
#[resolver]
impl FieldResolver<query::Hello8> for Hello8 {
    async fn resolve(&self, _: FieldContext<query::Hello8>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello9;
#[resolver]
impl FieldResolver<query::Hello9> for Hello9 {
    async fn resolve(&self, _: FieldContext<query::Hello9>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}

struct Hello10;
#[resolver]
impl FieldResolver<query::Hello10> for Hello10 {
    async fn resolve(&self, _: FieldContext<query::Hello10>) -> Result<Option<String>> {
        Ok(Some("Hello!".into()))
    }
}
