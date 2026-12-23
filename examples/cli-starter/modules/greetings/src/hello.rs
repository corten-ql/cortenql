//! Ten resolvers that say hello.

use crate::schema::query;
use cortenql::prelude::*;

#[resolver]
async fn hello1(_: FieldContext<query::Hello1>) -> FieldResult<query::Hello1> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello2(_: FieldContext<query::Hello2>) -> FieldResult<query::Hello2> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello3(_: FieldContext<query::Hello3>) -> FieldResult<query::Hello3> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello4(_: FieldContext<query::Hello4>) -> FieldResult<query::Hello4> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello5(_: FieldContext<query::Hello5>) -> FieldResult<query::Hello5> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello6(_: FieldContext<query::Hello6>) -> FieldResult<query::Hello6> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello7(_: FieldContext<query::Hello7>) -> FieldResult<query::Hello7> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello8(_: FieldContext<query::Hello8>) -> FieldResult<query::Hello8> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello9(_: FieldContext<query::Hello9>) -> FieldResult<query::Hello9> {
    Ok(Some("Hello!".into()))
}

#[resolver]
async fn hello10(_: FieldContext<query::Hello10>) -> FieldResult<query::Hello10> {
    Ok(Some("Hello!".into()))
}
