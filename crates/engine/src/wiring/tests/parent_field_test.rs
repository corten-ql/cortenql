// Ported from ParentFieldRequiredSelectionsContract.kt
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::harness::*;
use crate::api::engine_value::EngineValue;
use crate::runtime::execution::field_resolution_result::FieldResolutionResult;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::execution::step_info::ExecutionStepInfo;
use crate::runtime::instrumentation::{Instrumentation, Observation};
use crate::runtime::resolvers::data_fetcher::DataFetchingEnvironment;

/// Reads a field through the objects at the path.
fn read(selections: &str, path: &'static str) -> Resolver {
    let resolver = Resolver::new(move |call| async move {
        let (parents, name) = path.rsplit_once('.').unwrap();
        parents.split('.').try_fold(call.object, |object, parent| child(&object, parent))?.json(name)
    });
    resolver.object(required("User", selections))
}

/// A company with a user, whose `read` field uses the resolver. `parent` is the type of `User.parent`.
fn company(parent: &str, user: Resolver) -> Module {
    let sdl = format!(
        "extend type Query {{ organization: Organization company: Company }}
         type Organization {{ name: String company: Company }}
         interface Named {{ name: String }}
         union AnyCompany = Company
         type Company implements Named {{
             name: String address: Address organization: Organization @parent user: User users: [User]
         }}
         type Address {{ city: String }}
         type User {{ parent: {parent} @parent profile: Profile read: String }}
         type Profile {{ user: User @parent }}"
    );
    let users = Resolver::new(|call| async move { Ok(vec![call.new_object("User", json!({})); 2]) });
    module(&sdl)
        .object("Query.organization", json!({"name": "Engineering"}))
        .object("Query.company", json!({"name": "Airbnb"}))
        .object("Organization.company", json!({"name": "Airbnb"}))
        .object("Company.address", json!({"city": "San Francisco"}))
        .object("Company.user", json!({}))
        .field("Company.users", users)
        .object("User.profile", json!({}))
        .field("User.read", user)
}

#[tokio::test]
async fn resolvers_read_parents() {
    for (parent, selections, path, expected) in [
        ("Company", "parent { name }", "parent.name", "Airbnb"),
        ("Named", "parent { name }", "parent.name", "Airbnb"),
        ("AnyCompany", "parent { ... on Company { name } }", "parent.name", "Airbnb"),
        ("Company", "profile { user { parent { name } } }", "profile.user.parent.name", "Airbnb"),
        ("Company", "parent { address { city } }", "parent.address.city", "San Francisco"),
        ("Company", "one: parent { a: name } two: parent { b: name }", "one.a", "Airbnb"),
        ("Company", "one: parent { a: name } two: parent { b: name }", "two.b", "Airbnb"),
    ] {
        let runner = company(parent, read(selections, path)).engine();
        runner.assert_data("{ company { user { read } } }", json!({"company": {"user": {"read": expected}}})).await;
    }
}

#[tokio::test]
async fn parents_of_parents_and_of_list_items() {
    let runner = company("Company", read("parent { organization { name } }", "parent.organization.name")).engine();
    let expected = json!({"organization": {"company": {"user": {"read": "Engineering"}}}});
    runner.assert_data("{ organization { company { user { read } } } }", expected).await;
    let runner = company("Company", read("parent { name }", "parent.name")).engine();
    let expected = json!({"company": {"users": [{"read": "Airbnb"}, {"read": "Airbnb"}]}});
    runner.assert_data("{ company { users { read } } }", expected).await;
}

#[tokio::test]
async fn every_child_has_its_own_parent() {
    let sdl = "extend type Query { parents: [Parent] }
        type Parent { name: String firstChild: Child secondChild: Child } type Child { parent: Parent @parent }";
    let parents = Resolver::new(|call| async move {
        Ok(["Alice", "Bob"].map(|name| call.new_object("Parent", json!({ "name": name }))).to_vec())
    });
    let runner = module(sdl)
        .field("Query.parents", parents)
        .object("Parent.firstChild", json!({}))
        .object("Parent.secondChild", json!({}))
        .engine();
    let expected = ["Alice", "Bob"].map(|name| {
        let child = json!({"parent": {"name": name}});
        json!({"firstChild": child, "secondChild": child})
    });
    let query = "{ parents { firstChild { parent { name } } secondChild { parent { name } } } }";
    runner.assert_data(query, json!({ "parents": expected })).await;
}

#[tokio::test]
async fn checks_below_a_parent_can_fail() {
    let runner = company("Company", read("parent { name }", "parent.name"))
        .checker("Company.name", Checker::denying("no access to the name"))
        .engine();
    let result = runner.run("{ company { user { read } } }").await;
    assert_eq!(json!({"company": {"user": {"read": null}}}), data(&result));
    let [error] = &errors(&result)[..] else { panic!("{:?}", result.errors) };
    assert!(error.contains("no access to the name"), "{error}");
}

#[derive(Default)]
struct Fields {
    executed: Mutex<Vec<String>>,
    fetched: Mutex<Vec<String>>,
}
fn coordinate(step: &ExecutionStepInfo) -> Outcome<String> {
    Ok(format!("{}.{}", step.object_type()?.name, step.field_definition()?.name))
}
impl Instrumentation for Fields {
    fn begin_field_execution(
        &self,
        parameters: &ExecutionParameters,
    ) -> Outcome<Observation<Arc<FieldResolutionResult>>> {
        self.executed.lock().unwrap().push(coordinate(&parameters.step_info)?);
        Ok(None)
    }
    fn begin_field_fetching(&self, environment: &Arc<DataFetchingEnvironment>) -> Outcome<Observation<EngineValue>> {
        self.fetched.lock().unwrap().push(coordinate(&environment.parameters.step_info)?);
        Ok(None)
    }
}

#[tokio::test]
async fn parent_fields_are_not_instrumented() {
    let (fields, checks) = (Arc::new(Fields::default()), Arc::new(Mutex::new(0)));
    let (instrumentation, checked) = (fields.clone(), checks.clone());
    let checker = Checker::new(move |_, _| {
        *checked.lock().unwrap() += 1;
        Ok(())
    });
    let runner = company("Company", read("parent { name }", "parent.name"))
        .checker("Company.name", checker)
        .config(|config| config.instrumentation = instrumentation)
        .engine();
    runner.assert_data("{ company { user { read } } }", json!({"company": {"user": {"read": "Airbnb"}}})).await;
    assert_eq!(1, *checks.lock().unwrap());
    for names in [&fields.executed, &fields.fetched] {
        let names = names.lock().unwrap();
        assert!(names.iter().any(|name| name == "Company.name"), "{names:?}");
        assert!(!names.iter().any(|name| name == "User.parent"), "{names:?}");
    }
}
