//! Scalars, `@oneOf`, scopes and failures.
use crate::support::*;
use cortenql::ErroneousFieldException;
use cortenql::FieldError;
use serde_json::json;

#[resolver]
async fn query_viewer(ctx: FieldContext<query::Viewer>) -> FieldResult<query::Viewer> {
    Ok(req(&ctx).viewer.clone())
}

#[resolver]
async fn query_internal_only(_ctx: FieldContext<query::InternalOnly>) -> FieldResult<query::InternalOnly> {
    Ok(Some("internal".into()))
}

#[resolver]
async fn query_public_only(_ctx: FieldContext<query::PublicOnly>) -> FieldResult<query::PublicOnly> {
    Ok(Some("public".into()))
}

#[resolver]
async fn query_scalars(ctx: FieldContext<query::Scalars>) -> FieldResult<query::Scalars> {
    let a = ctx.arguments();
    Scalars::builder(&ctx)
        .int_v(a.int_v()?)
        .float_v(a.float_v()?)
        .string(a.string()?)
        .boolean_v(a.boolean_v()?)
        .id(a.id()?)
        .long_v(a.long_v()?)
        .short_v(a.short_v()?)
        .byte_v(a.byte_v()?)
        .date(a.date()?)
        .date_time(a.date_time()?)
        .time(a.time()?)
        .big_decimal(a.big_decimal()?)
        .big_integer(a.big_integer()?)
        .json(a.json()?)
        .genre(a.genre()?)
        .ints(a.ints()?)
        .nested(a.nested()?)
        .build()
        .map(Some)
}

pub(crate) fn failure(kind: i32) -> Result<Option<String>> {
    match kind {
        0 => Ok(Some("fine".into())),
        1 => state("state 1"),
        2 => argument("argument 2"),
        3 => {
            let mut custom = FieldError::new("custom");
            custom.extensions = json!({ "code": "E3", "n": 3 }).as_object().unwrap().clone();
            Err(ErroneousFieldException::new(vec![custom, FieldError::new("second")]).into())
        }
        4 => state(""),
        _ => Ok(None),
    }
}

#[resolver]
async fn query_fail(ctx: FieldContext<query::Fail>) -> FieldResult<query::Fail> {
    let kind = ctx.arguments().kind()?;
    log(&ctx, format!("Query.fail {kind}"));
    failure(kind)
}

#[resolver]
async fn query_fail_int(ctx: FieldContext<query::FailInt>) -> FieldResult<query::FailInt> {
    Ok(failure(ctx.arguments().kind()?)?.map_or(7, |it| it.len() as i32))
}

#[resolver]
async fn query_fail_list(ctx: FieldContext<query::FailList>) -> FieldResult<query::FailList> {
    Ok(failure(ctx.arguments().kind()?)?.map(|_| vec![1, 2]))
}
