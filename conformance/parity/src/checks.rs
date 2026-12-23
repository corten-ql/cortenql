//! Access checkers of fields and types.
use crate::support::*;
use crate::Request;
use apollo_compiler::collections::IndexMap;
use cortenql::engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql::engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql::engine::api::engine_execution_context::EngineExecutionContext;
use cortenql::engine::api::engine_object_data::SyncEngineObjectData;
use cortenql::engine::api::engine_schema::EngineSchema;
use cortenql::engine::api::engine_value::EngineValue;
use cortenql::engine::api::required_selection_set::RequiredSelectionSet;
use cortenql::engine::api::selection_set_variable::SelectionSetVariable;
use cortenql::engine::api::selections_parser::parse_selections;
use cortenql::engine::api::variables_resolver::from_selection_set_variables;
use cortenql::engine::api::JsonMap;
use cortenql::errors::throwable::IllegalStateException;
use cortenql::GlobalIDCodec;
use cortenql::GlobalIDCodecDefault;
use futures_util::future::BoxFuture;
use futures_util::future::{ready, FutureExt};
use serde_json::Value;
use std::sync::Arc;

#[resolver]
async fn query_guarded(ctx: FieldContext<query::Guarded>) -> FieldResult<query::Guarded> {
    let level = ctx.arguments().level()?;
    log(&ctx, format!("Query.guarded {level}"));
    Ok(Some(format!("level {level}")))
}

struct Denied(Throwable, bool);

impl CheckerError for Denied {
    fn error(&self) -> Throwable {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        self.1
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        field_result
    }
}

type Data = Option<Arc<dyn SyncEngineObjectData>>;

struct Check {
    name: &'static str,
    required: CheckerSelectionSets,
    for_resolver: bool,
    denies: fn(&Request, &JsonMap, Data) -> Result<bool>,
}

impl CheckerExecutor for Check {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        arguments: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        context: &'a Arc<dyn EngineExecutionContext>,
        _: CheckerType,
    ) -> BoxFuture<'a, Result<CheckerResult>> {
        let context = Context::from_engine(&**context);
        let denied = (self.denies)(req(&context), arguments, object_data.get("it").cloned());
        ready(denied.map(|denied| {
            if !denied {
                return CheckerResult::Success;
            }
            let error = IllegalStateException(format!("denied {}", self.name)).into();
            CheckerResult::Error(Arc::new(Denied(error, self.for_resolver)))
        }))
        .boxed()
    }
}

pub(crate) struct Checks;

impl CheckerExecutorFactory for Checks {
    fn checker_executor_for_field(&self, _: &EngineSchema, ty: &str, field: &str) -> Found {
        match (ty, field) {
            ("Author", "email") => check("email", ty, Some("id"), true, &[], |req, _, author| {
                let viewer = req.viewer.as_deref();
                Ok(viewer != Some("admin") && viewer != Some(&local_id(&author)?))
            }),
            ("Author", "rivalId") => check("rivalId", ty, None, false, &[], |req, _, _| Ok(req.viewer.is_none())),
            ("Query", "guarded") => check("guarded", ty, None, true, &[], |req, arguments, _| {
                Ok(req.viewer.as_deref() != Some("admin") && arguments["level"].as_i64().unwrap() > 2)
            }),
            ("Mutation", "rename") => check("rename", ty, None, true, &[], |req, _, _| Ok(req.viewer.is_none())),
            ("Book", "sales") => check("sales", ty, Some("title author { name }"), true, &[], |_, _, book| {
                let name = match book.unwrap().get("author")? {
                    EngineValue::Null => return Ok(true),
                    EngineValue::Object(author) => author.as_sync().unwrap().get("name")?,
                    _ => unreachable!(),
                };
                Ok(name.to_json() == Some(Value::Null))
            }),
            ("Book", "summary") => check("summary", ty, None, true, &[], |req, _, _| {
                if req.viewer.as_deref() == Some("crash") {
                    argument("check crashed")
                } else {
                    Ok(false)
                }
            }),
            ("Author", "label") => {
                let up = [SelectionSetVariable::from_argument("up", "long")];
                check("label", ty, Some("displayName(upper: $up)"), true, &up, |_, _, author| {
                    Ok(read(&author, "displayName")? == "AUTHOR 2")
                })
            }
            _ => Ok(None),
        }
    }
    fn checker_executor_for_type(&self, _: &EngineSchema, ty: &str) -> Found {
        match ty {
            "Magazine" => check("Magazine", ty, Some("issue"), true, &[], |_, _, it| Ok(read(&it, "issue")? == 3)),
            "Review" => check("Review", ty, Some("rating"), true, &[], |_, _, it| Ok(read(&it, "rating")? == 1)),
            "Tip" => check("Tip", ty, None, true, &[], |req, _, _| Ok(req.viewer.as_deref() == Some("blocked"))),
            "Author" => check("Author", ty, Some("id"), true, &[], |req, _, author| {
                Ok(req.viewer.as_deref() == Some("blocked") && local_id(&author)? == "a2")
            }),
            _ => Ok(None),
        }
    }
}

type Found = Result<Option<Arc<dyn CheckerExecutor>>>;

pub(crate) fn check(
    name: &'static str,
    type_name: &str,
    fragment: Option<&str>,
    for_resolver: bool,
    variables: &[SelectionSetVariable],
    denies: fn(&Request, &JsonMap, Data) -> Result<bool>,
) -> Found {
    let mut required = CheckerSelectionSets::default();
    if let Some(fragment) = fragment {
        let selections = parse_selections(type_name, fragment)?;
        let resolvers = from_selection_set_variables(Some(&selections), None, variables, true, None)?;
        required.insert("it".into(), Some(Arc::new(RequiredSelectionSet::new(selections, resolvers, true)?)));
    }
    Ok(Some(Arc::new(Check { name, required, for_resolver, denies })))
}

pub(crate) fn read(data: &Data, field: &str) -> Result<Value> {
    Ok(data.as_ref().unwrap().get(field)?.to_json().unwrap_or_default())
}

pub(crate) fn local_id(data: &Data) -> Result<String> {
    Ok(GlobalIDCodecDefault.deserialize(read(data, "id")?.as_str().unwrap())?.local_id)
}
