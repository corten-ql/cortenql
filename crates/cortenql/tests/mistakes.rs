//! What a service says that does not start.
use cortenql::prelude::*;
use schema::person;

mod schema {
    cortenql::schema!("tests/schema/requirements.graphqls");
}

/// In a large app, a message without the name would leave a search through all resolvers.
#[tokio::test]
async fn a_mistake_in_what_a_resolver_requires_names_the_field() {
    macro_rules! message {
        ($module:ident, $($arguments:tt)*) => {{
            mod $module {
                use super::*;

                #[resolver($($arguments)*)]
                async fn label(_: FieldContext<person::Label>) -> FieldResult<person::Label> {
                    Ok(String::new())
                }
                pub fn module() -> Module {
                    Module::new(schema::SDL, cortenql::resolvers!("mistakes").unwrap())
                }
            }
            compose([$module::module()]).unwrap().build().await.err().unwrap().to_string()
        }};
    }
    for (message, reason) in [
        (message!(syntax, object = "first {"), "syntax error"),
        (message!(unused, object = "first", variables(x = object_field("first"))), "unused variables: x"),
        (message!(undeclared, query = "title(name: $name)"), "unresolvable variable references: [name]"),
    ] {
        let resolver = message.contains("What the resolver mistakes::") && message.contains("::label of Person.label");
        assert!(resolver && message.contains(reason), "{message}");
    }
    let message = message!(unknown, object = "nope");
    assert!(message.contains("in what Person.label requires: ") && message.contains("'nope'"), "{message}");
}
