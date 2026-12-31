// Ported from ParentFieldRequiredSelectionsContract.kt
use std::sync::{Arc, Mutex};

use serde_json::json;

use super::harness::*;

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
        .object("Query.company", json!({"name": "Acme"}))
        .object("Organization.company", json!({"name": "Acme"}))
        .object("Company.address", json!({"city": "San Francisco"}))
        .object("Company.user", json!({}))
        .field("Company.users", users)
        .object("User.profile", json!({}))
        .field("User.read", user)
}

#[tokio::test]
async fn resolvers_read_parents() {
    for (parent, selections, path, expected) in [
        ("Company", "parent { name }", "parent.name", "Acme"),
        ("Named", "parent { name }", "parent.name", "Acme"),
        ("AnyCompany", "parent { ... on Company { name } }", "parent.name", "Acme"),
        ("Company", "profile { user { parent { name } } }", "profile.user.parent.name", "Acme"),
        ("Company", "parent { address { city } }", "parent.address.city", "San Francisco"),
        ("Company", "one: parent { a: name } two: parent { b: name }", "one.a", "Acme"),
        ("Company", "one: parent { a: name } two: parent { b: name }", "two.b", "Acme"),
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
    let expected = json!({"company": {"users": [{"read": "Acme"}, {"read": "Acme"}]}});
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

#[tokio::test]
async fn parent_fields_are_not_fetched() {
    for step in [Step::ExecuteField, Step::FetchField] {
        let (steps, checks) = (Steps::default(), Arc::new(Mutex::new(0)));
        let checked = checks.clone();
        let checker = Checker::new(move |_, _| {
            *checked.lock().unwrap() += 1;
            Ok(())
        });
        let probe = steps.probe(step, |parameters| {
            let object_type = parameters.current_object_engine_result.object_type();
            Ok(format!("{}.{}", object_type.name, parameters.step_info.field_definition()?.name))
        });
        let runner = company("Company", read("parent { name }", "parent.name"))
            .checker("Company.name", checker)
            .config(|config| config.probe = probe)
            .engine();
        runner.assert_data("{ company { user { read } } }", json!({"company": {"user": {"read": "Acme"}}})).await;
        assert_eq!(1, *checks.lock().unwrap());
        let names = steps.get();
        assert!(names.contains(&"Company.name".to_owned()), "{names:?}");
        assert!(!names.contains(&"User.parent".to_owned()), "{names:?}");
    }
}

/// An object that was not reached through its parent does not have it. What is above it is another object.
#[tokio::test]
async fn an_object_of_another_type_is_not_the_parent() {
    let sdl = "extend type Query { company: Company other: Other } type Company { secret: String user: User }
        type Other { secret: String user: User } type User { parent: Company @parent }";
    let runner = module(sdl)
        .object("Query.company", json!({"secret": "of a company"}))
        .object("Query.other", json!({"secret": "of the other"}))
        .object("Company.user", json!({}))
        .object("Other.user", json!({}))
        .engine();
    let query = "{ company { user { parent { secret } } } other { user { parent { secret } } } }";
    let parent = json!({"secret": "of a company"});
    let expected = json!({"company": {"user": {"parent": parent}}, "other": {"user": {"parent": null}}});
    runner.assert_data(query, expected).await;
}
