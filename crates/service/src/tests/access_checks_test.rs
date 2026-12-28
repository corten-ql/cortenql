use apollo_compiler::collections::IndexMap;
use cortenql_engine::api::checker_executor::{
    CheckerExecutor, CheckerExecutorFactory, CheckerSelectionSets, CheckerType,
};
use cortenql_engine::api::checker_result::{CheckerError, CheckerResult, CheckerResultContext};
use cortenql_engine::api::resolved_engine_object_data::ResolvedEngineObjectData;
use cortenql_engine::api::selections_parser::parse_selections;

use super::*;
use cortenql_engine::runtime::select::create_selections_from_text;

const SDL: &str = "type Item { mine: Boolean open: Boolean name: String }  extend type Query { item: Item @resolver }";

/// Guards a field or a type of `Item`: this field of it has to be true.
#[derive(Clone)]
struct MustBeTrue {
    guarded: &'static str,
    field: &'static str,
    required: CheckerSelectionSets,
}
fn must_be_true(guarded: &'static str, field: &'static str) -> Arc<MustBeTrue> {
    let selections = parse_selections("Item", field).unwrap();
    let required = RequiredSelectionSet::new(selections, vec![], true).unwrap();
    let required = CheckerSelectionSets::from_iter([("key".to_owned(), Some(Arc::new(required)))]);
    Arc::new(MustBeTrue { guarded, field, required })
}
impl CheckerExecutorFactory for MustBeTrue {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        let is_guarded = self.guarded == format!("{type_name}.{field_name}");
        Ok(is_guarded.then(|| Arc::new(self.clone()) as _))
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        Ok((self.guarded == type_name).then(|| Arc::new(self.clone()) as _))
    }
}
impl CheckerExecutor for MustBeTrue {
    fn required_selection_sets(&self) -> &CheckerSelectionSets {
        &self.required
    }
    fn execute<'a>(
        &'a self,
        _: &'a JsonMap,
        object_data: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        _: &'a Context,
        _: CheckerType,
    ) -> BoxFuture<'a, Outcome<CheckerResult>> {
        async move {
            Ok(match object_data["key"].get(self.field)? {
                EngineValue::Scalar(JsonValue::Bool(true)) => CheckerResult::Success,
                _ => CheckerResult::Error(Arc::new(Denied(failure(self.field)))),
            })
        }
        .boxed()
    }
}
struct Denied(Throwable);
impl CheckerError for Denied {
    fn error(&self) -> Throwable {
        self.0.clone()
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        true
    }
    fn combine(self: Arc<Self>, field_result: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        field_result
    }
}

/// Both checks use the same key for what they require.
#[tokio::test]
async fn checks_that_are_added_later_do_not_replace_the_others() {
    for (guarded, denied) in [("Item.name", json!({"item": {"name": null}})), ("Item", json!({"item": null}))] {
        for (mine, open, message) in
            [(true, true, None), (false, true, Some("mine")), (true, false, Some("open")), (false, false, Some("mine"))]
        {
            let module = Module::new("test").field("Query.item", move |_, context| async move {
                let item = context.full_schema().schema().get_object("Item").unwrap().clone();
                let mut item = ResolvedEngineObjectData::builder(item);
                item.put("mine", json!(mine)).put("open", json!(open)).put("name", json!("a"));
                Ok(EngineValue::Object(item.into_object()))
            });
            let builder = module.builder(SDL).with_checker_executor_factory(must_be_true(guarded, "mine"));
            let cortenql = builder.with_checker_executor_factory(must_be_true(guarded, "open")).build().await.unwrap();
            let result = run(&cortenql, "{ item { name } }").await;
            let expected = if message.is_some() { &denied } else { &json!({"item": {"name": "a"}}) };
            assert_eq!(expected, &result["data"], "{guarded}: {result}");
            let error = result["errors"][0]["message"].as_str();
            assert_eq!(message.is_some(), error.is_some(), "{result}");
            assert!(error.unwrap_or_default().contains(message.unwrap_or_default()), "{result}");
        }
    }
}

/// Denies access to `Item.name` or to `Item`. Resolvers can still read it, or not, or the check itself fails.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Denying {
    ClientsOnly,
    Everybody,
    Failing,
}
struct DenyingChecks(&'static str, Denying);
impl CheckerExecutorFactory for DenyingChecks {
    fn checker_executor_for_field(
        &self,
        _: &EngineSchema,
        type_name: &str,
        field_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        Ok((self.0 == format!("{type_name}.{field_name}")).then(|| Arc::new(self.1) as _))
    }
    fn checker_executor_for_type(
        &self,
        _: &EngineSchema,
        type_name: &str,
    ) -> Outcome<Option<Arc<dyn CheckerExecutor>>> {
        Ok((self.0 == type_name).then(|| Arc::new(self.1) as _))
    }
}
impl CheckerExecutor for Denying {
    fn execute<'a>(
        &'a self,
        _: &'a JsonMap,
        _: &'a IndexMap<String, Arc<dyn SyncEngineObjectData>>,
        _: &'a Context,
        _: CheckerType,
    ) -> BoxFuture<'a, Outcome<CheckerResult>> {
        async move {
            match self {
                Denying::Failing => Err(failure("Failing")),
                _ => Ok(CheckerResult::Error(Arc::new(*self))),
            }
        }
        .boxed()
    }
}
impl CheckerError for Denying {
    fn error(&self) -> Throwable {
        failure(&format!("{self:?}"))
    }
    fn is_error_for_resolver(&self, _: &CheckerResultContext) -> bool {
        *self == Denying::Everybody
    }
    fn combine(self: Arc<Self>, _: Arc<dyn CheckerError>) -> Arc<dyn CheckerError> {
        self
    }
}

#[tokio::test]
async fn the_order_of_checks_does_not_decide_what_a_resolver_can_read() {
    use Denying::*;
    let sdl = "type Item { name: String } extend type Query { item: Item @resolver copy: String @resolver }";
    for guarded in ["Item.name", "Item"] {
        for (first, second, copy) in [
            (ClientsOnly, ClientsOnly, json!("a")),
            (ClientsOnly, Everybody, json!(null)),
            (Everybody, ClientsOnly, json!(null)),
            (ClientsOnly, Failing, json!(null)),
            (Failing, ClientsOnly, json!(null)),
        ] {
            let module = Module::new("test")
                .field("Query.item", |_, context| async move {
                    let item = context.full_schema().schema().get_object("Item").unwrap().clone();
                    let mut item = ResolvedEngineObjectData::builder(item);
                    item.put("name", json!("a"));
                    Ok(EngineValue::Object(item.into_object()))
                })
                .field("Query.copy", |_, context| async move {
                    let selections = create_selections_from_text(
                        context.full_schema(),
                        "Query",
                        "item { name }",
                        Default::default(),
                    )?;
                    let query = context.resolve_selection_set(&selections, Default::default()).await?;
                    let EngineValue::Object(item) = query.get("item")? else { panic!("no item") };
                    item.as_sync().unwrap().get("name")
                });
            let checks = |denying| Arc::new(DenyingChecks(guarded, denying));
            let builder = module.builder(sdl).with_checker_executor_factory(checks(first));
            let cortenql = builder.with_checker_executor_factory(checks(second)).build().await.unwrap();
            let result = run(&cortenql, "{ copy }").await;
            assert_eq!(copy, result["data"]["copy"], "{guarded} {first:?} {second:?}: {result}");
            // The client gets the error of the first one.
            let result = run(&cortenql, "{ item { name } }").await;
            let denied = if guarded == "Item" { json!({"item": null}) } else { json!({"item": {"name": null}}) };
            assert_eq!(denied, result["data"], "{result}");
            let message = result["errors"][0]["message"].as_str().unwrap();
            assert!(message.contains(&format!("{first:?}")), "{message}");
        }
    }
}
