use std::sync::Arc;

use cortenql_errors::throwable::{IllegalStateException, MessageException, Throwable};

use super::failure;
use super::stubs::{context, selections, StubContext};
use crate::api::batch_execution_context::invocation_context_for;
use crate::api::engine_execution_context::EngineExecutionContext;
use crate::api::node_resolver_executor::NodeSelector;
use crate::api::resolver_metadata::ResolverType;

fn node(id: &str) -> NodeSelector {
    NodeSelector { id: id.into(), selections: selections("id") }
}

#[test]
fn outside_a_batch_the_context_is_its_own_invocation_context() {
    let context = context();
    assert!(Arc::ptr_eq(&context, &invocation_context_for(&context, &node("a")).unwrap()));
}
#[test]
fn a_batch_selects_the_invocation_context() {
    let (first, second) = (context(), context());
    let missing = Throwable::from(IllegalStateException("Selector was never captured".into()));
    let find = {
        let (first, second, missing) = (first.clone(), second.clone(), missing.clone());
        move |id: &str| match id {
            "a" => Ok(first.clone()),
            "b" => Ok(second.clone()),
            _ => Err(missing.clone()),
        }
    };
    let batch: Arc<dyn EngineExecutionContext> =
        Arc::new(StubContext { batch: Some(Box::new(find)), ..StubContext::default() });
    assert!(Arc::ptr_eq(&first, &invocation_context_for(&batch, &node("a")).unwrap()));
    assert!(Arc::ptr_eq(&second, &invocation_context_for(&batch, &node("b")).unwrap()));
    assert_eq!(Some(missing), invocation_context_for(&batch, &node("c")).err());
}
#[test]
fn owned_selections_are_not_available_by_default() {
    let result = context().project_owned_selections(&selections("id"), ResolverType::Node);
    failure::<MessageException>(result);
}
