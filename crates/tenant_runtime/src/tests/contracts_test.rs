// Ported from DefaultsContractTest.kt, RootTypesSchemaClauseContractTest.kt, ParentFieldsContractTest.kt,
// IncludeDirectiveContractTest.kt, TempOneOfViolationContractTest.kt and SubqueryExecutionContractTest.kt
use cortenql_tenant_api::variables::Variables;

use super::contracts::*;
use super::*;

const SDL: &str = include_str!("../../../codegen/testdata/contracts.graphqls");

async fn run(module: TenantModule, query: &str) -> Response {
    run_with(SDL, [module], ExecutionInput::new(query)).await
}
async fn data(module: TenantModule, query: &str) -> JsonValue {
    run(module, query).await.into_data()
}
fn with_greeting() -> TenantModule {
    module().field::<custom_query::Greeting, _>(|ctx| async move {
        let arguments = ctx.arguments();
        Ok(Some(format!("Hello, {}{}", arguments.name()?, arguments.mark()?.unwrap_or_default())))
    })
}
/// Twice the number, or -1 without an input.
fn with_inner() -> TenantModule {
    module().field::<custom_query::Inner, _>(|ctx| async move {
        ctx.arguments().inp()?.map_or(Ok(-1), |input| Ok(input.x()? * 2))
    })
}

#[tokio::test]
async fn required_selections_and_subqueries_use_the_custom_query_type() {
    let module = with_greeting()
        .field_with::<custom_query::SelectedGreeting, _>(
            || Requirements::query("greeting(name: \"Selection\")"),
            |ctx| async move { ctx.query_value().await?.greeting() },
        )
        .field::<custom_query::QueriedGreeting, _>(|ctx| async move {
            let query: CustomQuery = ctx.query("{ greeting(name: \"Runtime\") }", Variables::new()).await?;
            query.greeting()
        });
    let expected = json!({ "selectedGreeting": "Hello, Selection", "queriedGreeting": "Hello, Runtime" });
    assert_eq!(expected, data(module, "{ selectedGreeting queriedGreeting }").await);
}

#[tokio::test]
async fn mutations_within_mutations_use_the_custom_mutation_type() {
    let module = module()
        .field::<custom_mutation::Save, _>(
            |ctx| async move { Ok(Some(format!("saved {}", ctx.arguments().content()?))) },
        )
        .field::<custom_mutation::Relay, _>(|ctx| async move {
            let variables = Variables::new().with("content", ctx.arguments().content()?);
            let mutation = "mutation ($content: String!) { save(content: $content) }";
            let mutation: CustomMutation = ctx.mutation(mutation, variables).await?;
            mutation.save()
        });
    let expected = json!({ "save": "saved a", "relay": "saved b" });
    assert_eq!(expected, data(module, "mutation { save(content: \"a\") relay(content: \"b\") }").await);
}

#[tokio::test]
async fn defaults_are_filled_in_for_input_objects_but_not_for_null() {
    for (selection, expected) in
        [("inner(inp: {})", 2), ("inner(inp: { x: 4 })", 8), ("inner(inp: null)", -1), ("inner", -1)]
    {
        let module = with_inner().field_with::<custom_query::Outer, _>(
            move || Requirements::query(selection),
            |ctx| async move { ctx.query_value().await?.inner_or_throw() },
        );
        assert_eq!(json!({ "outer": expected }), data(module, "{ outer }").await, "{selection}");
    }
}

#[tokio::test]
async fn defaults_of_arguments_are_filled_in_and_passed_on() {
    for (query, expected) in [("{ outer }", 2), ("{ outer(arg: {}) }", 2), ("{ outer(arg: { x: 3 }) }", 6)] {
        let reading =
            module().field::<custom_query::Outer, _>(|ctx| async move { Ok(ctx.arguments().arg()?.x()? * 2) });
        assert_eq!(json!({ "outer": expected }), data(reading, query).await, "{query}");
        let passing_on = with_inner().field_with::<custom_query::Outer, _>(
            || Requirements::query("inner(inp: $var)").with_variable(Variable::from_argument("var", "arg")),
            |ctx| async move { ctx.query_value().await?.inner_or_throw() },
        );
        assert_eq!(json!({ "outer": expected }), data(passing_on, query).await, "{query}");
    }
}

#[tokio::test]
async fn one_of_inputs_from_variables_providers() {
    let choosing = |choose: fn(ChoiceBuilder) -> ChoiceBuilder| {
        module()
            .field::<custom_query::Choose, _>(|ctx| async move {
                let choice = ctx.arguments().choice()?;
                Ok(Some(format!("{:?} {:?}", choice.text()?, choice.number()?)))
            })
            .field_with::<custom_query::Chosen, _>(
                move || {
                    let provider = VariablesProvider::new(&["choice: Choice!"], move |ctx| async move {
                        Ok(Variables::new().with("choice", choose(Choice::builder(&ctx)).build()?))
                    });
                    Requirements::query("choose(choice: $choice)").with_variables_provider(provider)
                },
                |ctx| async move { ctx.query_value().await?.choose_or_throw() },
            )
    };
    let valid = choosing(|choice| choice.text("hello".to_owned()));
    assert_eq!(json!({ "chosen": "Some(\"hello\") None" }), data(valid, "{ chosen }").await);
    for choose in [
        (|choice| choice.text("hello".to_owned()).number(None)) as fn(ChoiceBuilder) -> ChoiceBuilder,
        |choice| choice.text(None),
        |choice| choice,
    ] {
        let Response { data, errors } = run(choosing(choose), "{ chosen }").await;
        assert_eq!(json!({ "chosen": null }), data);
        assert!(errors.iter().any(|error| error.contains("@oneOf type Choice")), "{errors:?}");
    }
}

#[tokio::test]
async fn children_read_the_parent_of_each_field() {
    let module = module()
        .field::<custom_query::Parents, _>(|ctx| async move {
            let parent = |name| Parent::builder(&ctx).name(name).build().map(Some);
            ctx.arguments().names()?.into_iter().map(parent).collect::<Result<_>>().map(Some)
        })
        .field::<parent::FirstChild, _>(|ctx| async move { Child::builder(&ctx).build().map(Some) })
        .field::<parent::SecondChild, _>(|ctx| async move { Child::builder(&ctx).build().map(Some) })
        .field_with::<child::ParentName, _>(
            || Requirements::object("parent { name }"),
            |ctx| async move {
                let parent = ctx.object_value().await?.parent_or_throw()?;
                parent.unwrap().name()
            },
        );
    // Both with and without the name in the request.
    for name in ["", "name"] {
        let fields = format!("firstChild {{ parentName }} secondChild {{ parentName }} {name}");
        let query = format!("{{ parents(names: [\"Alice\", \"Bob\"]) {{ {fields} }} }}");
        let parent = |name_of_parent: &str| {
            let child = json!({ "parentName": name_of_parent });
            let mut parent = json!({ "firstChild": child, "secondChild": child });
            if !name.is_empty() {
                parent["name"] = json!(name_of_parent);
            }
            parent
        };
        let expected = json!({ "parents": [parent("Alice"), parent("Bob")] });
        assert_eq!(expected, data(module.clone(), &query).await);
    }
}

#[tokio::test]
async fn resolvers_of_excluded_fields_are_not_called() {
    let module = with_greeting().field::<custom_query::Inner, _>(|_| async { panic!("is not called") });
    assert_eq!(json!({}), data(module.clone(), "{ inner @include(if: false) }").await);
    let query = "query ($yes: Boolean!) { greeting @include(if: $yes) inner @skip(if: $yes) }";
    let variables = json!({ "yes": true }).as_object().unwrap().clone();
    let input = ExecutionInput::builder().operation_text(query).variables(variables).build();
    let response = run_with(SDL, [module], input.unwrap()).await;
    assert_eq!(json!({ "greeting": "Hello, you" }), response.into_data());
}

/// The argument then has its default. Upstream's first engine does not refuse this for required
/// variables either.
#[tokio::test]
async fn variables_of_queries_that_were_not_supplied() {
    for name_type in ["String", "String!"] {
        let module = with_greeting().field::<custom_query::QueriedGreeting, _>(move |ctx| async move {
            let query = format!("query ($name: {name_type}, $mark: String) {{ greeting(name: $name, mark: $mark) }}");
            let query: CustomQuery = ctx.query(&query, Variables::new().with("mark", "!".to_owned())).await?;
            query.greeting_or_throw()
        });
        assert_eq!(json!({ "queriedGreeting": "Hello, you!" }), data(module, "{ queriedGreeting }").await);
    }
}

/// Each item asks for another greeting, and one of them fails.
#[tokio::test]
async fn subqueries_of_the_items_of_a_batch() {
    let greeting = |ctx: FieldContext<custom_query::Greeting>| async move {
        let name = ctx.arguments().name()?;
        if name == "bad" {
            Err(failure("no greeting"))
        } else {
            Ok(Some(name))
        }
    };
    let items = |ctx: FieldContext<custom_query::Items>| async move {
        let item = |mode| Item::builder(&ctx).mode(mode).build();
        ctx.arguments().modes()?.into_iter().map(item).collect::<Result<_>>().map(Some)
    };
    let values = |contexts: Vec<FieldContext<item::Value>>| async move {
        let count = contexts.len();
        let value = |ctx: FieldContext<item::Value>| async move {
            let mode = ctx.object_value().await?.mode_or_throw()?;
            let variables = Variables::new().with("name", mode.trim_start_matches("recover ").to_owned());
            let query: CustomQuery = ctx.query("query ($name: String!) { greeting(name: $name) }", variables).await?;
            let name = match query.greeting_or_throw() {
                Err(_) if mode.starts_with("recover") => Some("recovered".to_owned()),
                other => other?,
            };
            Ok(name.map(|name| format!("{name} of {count}")))
        };
        Ok(futures_util::future::join_all(contexts.into_iter().map(value)).await)
    };
    let module = module()
        .field::<custom_query::Greeting, _>(greeting)
        .field::<custom_query::Items, _>(items)
        .batch_field::<item::Value, _>(|| Requirements::object("mode"), values);
    let Response { data, errors } = run(module, "{ items(modes: [\"a\", \"recover bad\", \"bad\"]) { value } }").await;
    let expected = json!({ "items": [{ "value": "a of 3" }, { "value": "recovered of 3" }, { "value": null }] });
    assert_eq!(expected, data);
    assert_eq!(1, errors.len(), "{errors:?}");
    assert!(errors[0].starts_with("items.2.value: ") && errors[0].contains("no greeting"), "{errors:?}");
}
