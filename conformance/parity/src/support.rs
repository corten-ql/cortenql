//! What the resolvers share: the log, texts as Kotlin prints them, and two macros for resolvers of fields.
use cortenql::errors::throwable::IllegalStateException;
pub(crate) use cortenql::prelude::*;
use cortenql::tenant_api::reflect::OutputField;
use cortenql::tenant_api::resolver::ResolverField;
use cortenql::IllegalArgumentException;

pub(crate) use crate::schema::*;
use crate::Request;

pub(crate) fn req(ctx: &Context) -> &Request {
    ctx.request_context::<Request>().expect("every request has one")
}
pub(crate) fn log(ctx: &Context, text: String) {
    req(ctx).log.lock().expect("no resolver panics while it has the log").push(text);
}
pub(crate) fn state<T>(text: impl Into<String>) -> Result<T> {
    Err(IllegalStateException(text.into()).into())
}
pub(crate) fn argument<T>(text: impl Into<String>) -> Result<T> {
    Err(IllegalArgumentException(text.into()).into())
}

pub(crate) type Args<F> = <F as ResolverField>::Arguments;

pub(crate) type Out<F> = <F as OutputField>::Value;

/// A field resolver: `field!(Name, marker, requirements, |ctx| body)`.
macro_rules! field {
    ($name:ident, $field:ty, |$ctx:ident| $body:expr) => {
        field!($name, $field, Requirements::default(), |$ctx| $body);
    };
    ($name:ident, $field:ty, $requires:expr, |$ctx:ident| $body:expr) => {
        struct $name;
        #[resolver]
        impl FieldResolver<$field> for $name {
            fn requires(&self) -> Requirements<Args<$field>> {
                $requires
            }
            async fn resolve(&self, $ctx: FieldContext<$field>) -> Result<Out<$field>> {
                $body
            }
        }
    };
}

pub(crate) use field;
