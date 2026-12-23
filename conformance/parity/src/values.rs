//! Scalars, `@oneOf`, scopes and failures.
use crate::support::*;
use cortenql::ErroneousFieldException;
use cortenql::FieldError;
use serde_json::json;

field!(QueryViewer, query::Viewer, |ctx| Ok(req(&ctx).viewer.clone()));

field!(QueryInternalOnly, query::InternalOnly, |_ctx| Ok(Some("internal".into())));

field!(QueryPublicOnly, query::PublicOnly, |_ctx| Ok(Some("public".into())));

field!(QueryScalars, query::Scalars, |ctx| {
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
});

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

field!(QueryFail, query::Fail, |ctx| {
    let kind = ctx.arguments().kind()?;
    log(&ctx, format!("Query.fail {kind}"));
    failure(kind)
});

field!(QueryFailInt, query::FailInt, |ctx| Ok(failure(ctx.arguments().kind()?)?.map_or(7, |it| it.len() as i32)));

field!(QueryFailList, query::FailList, |ctx| Ok(failure(ctx.arguments().kind()?)?.map(|_| vec![1, 2])));
