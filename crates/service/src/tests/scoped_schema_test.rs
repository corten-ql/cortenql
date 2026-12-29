// Ported from ViaductScopedSchemaIntegrationTest.kt, ScopeFilteringIntrospectionTest.kt and ViaductOSSEndToEndTest.kt
use super::*;
use crate::schema_configuration::ScopeConfig;
use crate::schema_registry::SchemaNotFoundError;
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_graphql::schema_scope_validation_error::SchemaScopeValidationError;

const SDL: &str = r#"
    type One @scope(to: ["SCOPE1"]) { value: String! }
    extend type Query @scope(to: ["SCOPE1"]) { one: One  both: Int }
    type Two @scope(to: ["SCOPE2"]) { value: String! }
    extend type Query @scope(to: ["SCOPE2"]) { two: Two }
    type Foo implements Node @resolver @scope(to: ["*"]) { id: ID! }"#;

fn scoped(scope: &str) -> ScopeConfig {
    ScopeConfig::scoped(format!("{scope}_ONLY"), [scope]).unwrap()
}
async fn cortenql() -> (CortenQL, SchemaId, SchemaId) {
    let scopes = [scoped("SCOPE1"), scoped("SCOPE2")];
    let [one, two] = scopes.each_ref().map(ScopeConfig::schema_id);
    let configuration = SchemaConfiguration::from_sdl(SDL).with_scopes(scopes);
    let module = Module::new("test").value("Query.both", json!(1));
    (
        module
            .builder("")
            .with_schema_configuration(configuration)
            .with_lenient_resolver_validation(true)
            .build()
            .await
            .unwrap(),
        one,
        two,
    )
}

#[tokio::test]
async fn clients_can_only_use_the_fields_of_their_schema() {
    let (cortenql, one, two) = cortenql().await;
    assert_eq!(data(json!({"one": null, "both": 1})), run_for(&cortenql, &one, "{ one { value } both }").await);
    assert_eq!(data(json!({"two": null})), run_for(&cortenql, &two, "{ two { value } }").await);
    for (id, field) in [(&one, "two"), (&two, "one")] {
        let errors = messages(&cortenql, id, &format!("{{ {field} {{ value }} }}")).await;
        let [error] = &errors[..] else { panic!("{errors:?}") };
        assert!(error.contains(&format!("Field '{field}' in type 'Query' is undefined")), "{error}");
    }
}

#[tokio::test]
async fn introspection_shows_only_what_is_in_scope() {
    let (cortenql, one, two) = cortenql().await;
    for (id, expected) in [(one, ["one", "both", "node", "nodes"].as_slice()), (two, &["two", "node", "nodes"])] {
        let result = run_for(&cortenql, &id, r#"{ __type(name: "Query") { fields { name } } }"#).await;
        let fields = result["data"]["__type"]["fields"].as_array().unwrap();
        let mut fields: Vec<_> = fields.iter().map(|field| field["name"].as_str().unwrap()).collect();
        let mut expected = expected.to_vec();
        fields.sort_unstable();
        expected.sort_unstable();
        assert_eq!(expected, fields);
    }
}

#[tokio::test]
async fn variables_cannot_have_what_is_out_of_scope() {
    let sdl = r#"
        extend type Query @scope(to: ["PUBLIC", "ADMIN"]) {
            search(filter: Filter, level: Level, order: Order): String @resolver
        }
        input Filter @scope(to: ["PUBLIC", "ADMIN"]) { text: String }
        extend input Filter @scope(to: ["ADMIN"]) { deleted: Boolean = false }
        enum Level @scope(to: ["PUBLIC", "ADMIN"]) { LOW }
        extend enum Level @scope(to: ["ADMIN"]) { SECRET }
        input Order @scope(to: ["PUBLIC", "ADMIN"]) { first: Int, level: Level = SECRET }"#;
    let scopes = [scoped("PUBLIC"), scoped("ADMIN")];
    let [public, admin] = scopes.each_ref().map(ScopeConfig::schema_id);
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes(scopes);
    let module = Module::new("test")
        .field("Query.search", |arguments, _| async move { Ok(json!(json!(arguments).to_string()).into()) });
    let cortenql = module.builder("").with_schema_configuration(configuration).build().await.unwrap();
    let search = async |id: &SchemaId, variables: JsonValue| {
        let query = "query($filter: Filter, $level: Level, $order: Order) { search(filter: $filter, level: $level, order: $order) }";
        let input = ExecutionInput::builder()
            .schema_id(id.clone())
            .operation_text(query)
            .variables(variables.as_object().unwrap().clone());
        let result = cortenql.execute(input.build().unwrap()).await.unwrap().to_specification();
        serde_json::from_str::<JsonValue>(result.get("data")?["search"].as_str()?).ok()
    };

    for variables in [json!({"filter": {"deleted": true}}), json!({"level": "SECRET"})] {
        assert_eq!(None, search(&public, variables.clone()).await);
        assert_eq!(Some(variables.clone()), search(&admin, variables).await);
    }
    // The resolver gets the default of a field that the client cannot see, and a default that it cannot see.
    let expected = json!({"filter": {"text": "a", "deleted": false}});
    assert_eq!(Some(expected), search(&public, json!({"filter": {"text": "a"}})).await);
    let expected = json!({"order": {"first": 1, "level": "SECRET"}});
    assert_eq!(Some(expected), search(&public, json!({"order": {"first": 1}})).await);
    assert_eq!(None, search(&public, json!({"order": {"level": "SECRET"}})).await);
}

#[tokio::test]
async fn introspection_below_the_root_shows_only_what_is_in_scope() {
    let sdl = r#"
        extend type Query @scope(to: ["PUBLIC"]) { viewer: Viewer }
        type Viewer @scope(to: ["PUBLIC"]) { query: Query }
        type Hidden @scope(to: ["ADMIN"]) { value: Int }"#;
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes([scoped("PUBLIC")]);
    let module = Module::new("test").field("Query.viewer", |_, context| async move {
        let object =
            |name| EngineObjectDataBuilder::from(context.full_schema().schema().get_object(name).unwrap().clone());
        let mut viewer = object("Viewer");
        viewer.put("query", EngineValue::Object(object("Query").build()));
        Ok(EngineValue::Object(viewer.build()))
    });
    let cortenql = module.builder("").with_schema_configuration(configuration).build().await.unwrap();
    let query = r#"{ viewer { query {
        hidden: __type(name: "Hidden") { name }
        visible: __type(name: "Viewer") { name }
        __schema { types { name } }
    } } }"#;
    let result = run_for(&cortenql, &scoped("PUBLIC").schema_id(), query).await;
    let answers = &result["data"]["viewer"]["query"];
    assert_eq!((&json!(null), &json!({"name": "Viewer"})), (&answers["hidden"], &answers["visible"]));
    assert!(!answers["__schema"]["types"].as_array().unwrap().contains(&json!({"name": "Hidden"})), "{answers}");
}

#[tokio::test]
async fn answers_have_only_what_is_in_scope() {
    let sdl = r#"
        interface Animal @scope(to: ["PUBLIC", "ADMIN"]) { name: String level: Level }
        type Cat implements Animal @scope(to: ["PUBLIC", "ADMIN"]) { name: String level: Level }
        type Spy implements Animal @scope(to: ["ADMIN"]) { name: String level: Level }
        type Dog @scope(to: ["PUBLIC", "ADMIN"]) { name: String }
        union Pet @scope(to: ["PUBLIC", "ADMIN"]) = Cat
        extend union Pet @scope(to: ["ADMIN"]) = Dog
        enum Level @scope(to: ["PUBLIC", "ADMIN"]) { LOW }
        extend enum Level @scope(to: ["ADMIN"]) { SECRET }
        extend type Query @scope(to: ["PUBLIC", "ADMIN"]) { animals: [Animal] pet: Pet level: Level levels: [Level] }"#;
    let scopes = [scoped("PUBLIC"), scoped("ADMIN")];
    let [public, admin] = scopes.each_ref().map(ScopeConfig::schema_id);
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes(scopes);
    let object = |context: &Arc<dyn EngineExecutionContext>, name: &str, fields: &[(&str, &str)]| {
        let object_type = context.full_schema().schema().get_object(name).unwrap().clone();
        let mut object = EngineObjectDataBuilder::from(object_type);
        for (field, value) in fields {
            object.put(*field, json!(value));
        }
        EngineValue::Object(object.build())
    };
    let module = Module::new("test")
        .field("Query.animals", move |_, context| async move {
            let animals = [("Cat", "LOW"), ("Spy", "LOW"), ("Cat", "SECRET")];
            let animals = animals.map(|(name, level)| object(&context, name, &[("name", name), ("level", level)]));
            Ok(EngineValue::List(animals.into()))
        })
        .field("Query.pet", move |_, context| async move { Ok(object(&context, "Dog", &[("name", "Rex")])) })
        .value("Query.level", json!("SECRET"))
        .value("Query.levels", json!(["LOW", "SECRET"]));
    let cortenql = module.builder("").with_schema_configuration(configuration).build().await.unwrap();

    let query = "{ animals { __typename level } pet { __typename } level levels }";
    let animal = |name: &str, level: &str| json!({ "__typename": name, "level": level });
    let expected = json!({ "animals": [animal("Cat", "LOW"), animal("Spy", "LOW"), animal("Cat", "SECRET")],
        "pet": { "__typename": "Dog" }, "level": "SECRET", "levels": ["LOW", "SECRET"] });
    assert_eq!(data(expected), run_for(&cortenql, &admin, query).await);

    let result = run_for(&cortenql, &public, query).await;
    let expected = json!({ "animals": [animal("Cat", "LOW"), null, { "__typename": "Cat", "level": null }],
        "pet": null, "level": null, "levels": ["LOW", null] });
    assert_eq!(expected, result["data"]);
    assert_eq!(5, result["errors"].as_array().unwrap().len());
    let text = result.to_string();
    assert!(!["Spy", "Dog", "SECRET"].iter().any(|hidden| text.contains(hidden)), "{text}");
}

#[tokio::test]
async fn unknown_schemas_give_an_error() {
    let (cortenql, ..) = cortenql().await;
    for id in [SchemaId::Base, SchemaId::None, SchemaId::scoped("other", ["SCOPE1"]).unwrap()] {
        assert_eq!([format!("Schema not found for schemaId={id}")], messages(&cortenql, &id, "{ both }").await[..]);
        let result = cortenql.execute(ExecutionInput::new("{ both }", id.clone())).await.unwrap();
        assert!(!result.is_data_present());
        assert!(cortenql.applied_scopes(&id).unwrap_err().is::<SchemaNotFoundError>());
    }
}

#[test]
fn applied_scopes() {
    let cortenql = |sdl| {
        let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes([scoped("SCOPE1")]);
        let schemas = Arc::new(schemas(&configuration).unwrap());
        CortenQL::new(Arc::new(FakeEngine { schemas, execute: Arc::new(|_, _| unreachable!()) }))
    };
    let scopes = |sdl| Vec::from_iter(cortenql(sdl).applied_scopes(&scoped("SCOPE1").schema_id()).unwrap());
    assert_eq!(["SCOPE1"], scopes(r#"extend type Query @scope(to: ["SCOPE1"]) { field: Int }"#)[..]);
    // A type keeps the directives of all its extensions, also of those that are out of scope.
    assert_eq!(["SCOPE1", "SCOPE2"], scopes(SDL)[..]);
}

#[tokio::test]
async fn every_part_of_a_type_needs_a_scope() {
    let sdl = r#"
        extend type Query @scope(to: ["public"]) { hello: String }
        extend type Query { omitted: String }"#;
    let configuration =
        SchemaConfiguration::from_sdl(sdl).with_scopes([ScopeConfig::scoped("public", ["public"]).unwrap()]);
    let error = CortenQL::builder().with_schema_configuration(configuration).build().await.err().unwrap();
    assert!(error.is::<SchemaScopeValidationError>(), "{error}");
    assert!(error.to_string().starts_with("No scope directives found from node: '"), "{error}");
}

#[tokio::test]
async fn refused_requests_have_no_data() {
    let (cortenql, one, _) = cortenql().await;
    for query in [
        "query",
        "{ unknown }",
        "query($v: Int!) { __typename @skip(if: false) }",
        "query A { __typename } query B { __typename }",
    ] {
        let result = cortenql.execute(ExecutionInput::new(query, one.clone())).await.unwrap();
        assert!(!result.is_data_present() && !result.errors().is_empty(), "{query}");
        assert!(!result.to_specification().contains_key("data"), "{query}");
    }
    let result = cortenql.execute(ExecutionInput::new("query", one.clone())).await.unwrap();
    let [error] = result.errors() else { panic!("{:?}", result.errors()) };
    assert!(error.message.starts_with("Invalid syntax"), "{}", error.message);
    assert_eq!(json!("InvalidSyntax"), result.to_specification()["errors"][0]["extensions"]["classification"]);
}

#[tokio::test]
async fn a_fragment_applies_only_where_the_client_sees_the_interface() {
    let sdl = r#"
        interface Person @scope(to: ["PUBLIC", "ADMIN"]) { name: String }
        interface Noted @scope(to: ["PUBLIC", "ADMIN"]) { note: String }
        type Employee implements Person & Noted @scope(to: ["PUBLIC", "ADMIN"]) { name: String note: String }
        type Customer implements Person @scope(to: ["PUBLIC", "ADMIN"]) { name: String }
        extend type Customer implements Noted @scope(to: ["ADMIN"]) { note: String }
        union Contact @scope(to: ["PUBLIC", "ADMIN"]) = Employee | Customer
        extend type Query @scope(to: ["PUBLIC", "ADMIN"]) {
            customer: Customer person: Person contacts: [Contact]
        }"#;
    let scopes = [scoped("PUBLIC"), scoped("ADMIN")];
    let [public, admin] = scopes.each_ref().map(ScopeConfig::schema_id);
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes(scopes);
    let object = |context: &Arc<dyn EngineExecutionContext>, name: &str| {
        let mut object =
            EngineObjectDataBuilder::from(context.full_schema().schema().get_object(name).unwrap().clone());
        object.put("name", json!("Ann"));
        object.put("note", json!(format!("note of {name}")));
        EngineValue::Object(object.build())
    };
    let module = Module::new("test")
        .field("Query.customer", move |_, context| async move { Ok(object(&context, "Customer")) })
        .field("Query.person", move |_, context| async move { Ok(object(&context, "Customer")) })
        .field("Query.contacts", move |_, context| async move {
            Ok(EngineValue::List(["Employee", "Customer"].map(|name| object(&context, name)).into()))
        });
    let cortenql = module.builder("").with_schema_configuration(configuration).build().await.unwrap();

    let inline = "{ customer { name ... on Person { ... on Noted { note } } }
        person { ... on Noted { note } } contacts { ... on Noted { note } } }";
    let spread = "{ customer { name ... on Person { ...Note } } person { ...Note } contacts { ...Note } }
        fragment Note on Noted { note }";
    let employee = json!({ "note": "note of Employee" });
    let customer = json!({ "note": "note of Customer" });
    let everything = json!({ "customer": { "name": "Ann", "note": "note of Customer" }, "person": customer,
        "contacts": [employee, customer] });
    let visible = json!({ "customer": { "name": "Ann" }, "person": {}, "contacts": [employee, {}] });
    // Both clients use the same cache of plans. The one that sees more comes first and last.
    for query in [inline, spread] {
        for (id, expected) in [(&admin, &everything), (&public, &visible), (&admin, &everything)] {
            assert_eq!(data(expected.clone()), run_for(&cortenql, id, query).await, "{id}");
        }
    }
}

#[tokio::test]
async fn introspection_shows_no_hidden_parts_of_default_values() {
    let sdl = r#"
        enum Level @scope(to: ["PUBLIC", "ADMIN"]) { LOW }
        extend enum Level @scope(to: ["ADMIN"]) { SECRET }
        input Filter @scope(to: ["PUBLIC", "ADMIN"]) { text: String level: Level = SECRET next: [Filter] any: JSON }
        extend input Filter @scope(to: ["ADMIN"]) { list: String }
        extend type Query @scope(to: ["PUBLIC", "ADMIN"]) {
            search(
                plain: Int = 1, low: Level = LOW, level: Level! = SECRET, levels: [Level] = [LOW, SECRET]
                filter: Filter = { text: "a", list: "internal", next: [{ list: "b", any: { list: 1 } }] }
                nested: Filter = { next: { level: SECRET } }
            ): String @resolver
        }"#;
    let scopes = [scoped("PUBLIC"), scoped("ADMIN")];
    let [public, admin] = scopes.each_ref().map(ScopeConfig::schema_id);
    let configuration = SchemaConfiguration::from_sdl(sdl).with_scopes(scopes);
    let module = Module::new("test")
        .field("Query.search", |arguments, _| async move { Ok(json!(arguments["filter"].to_string()).into()) });
    let cortenql = module.builder("").with_schema_configuration(configuration).build().await.unwrap();

    let query = r#"{ query: __type(name: "Query") { fields { name args { name defaultValue } } }
        filter: __type(name: "Filter") { inputFields { name defaultValue } } }"#;
    let defaults = async |id: &SchemaId| {
        let result = run_for(&cortenql, id, query).await;
        let fields = result["data"]["query"]["fields"].as_array().unwrap().clone();
        let search = fields.into_iter().find(|field| field["name"] == "search").unwrap();
        let level = result["data"]["filter"]["inputFields"][1]["defaultValue"].clone();
        let of_arguments = search["args"].as_array().unwrap().iter().map(|argument| argument["defaultValue"].clone());
        of_arguments.chain([level]).collect::<Vec<_>>()
    };
    let expected =
        [json!("1"), json!("LOW"), json!(null), json!(null), json!(r#"{text: "a", next: [{any: {list: 1}}]}"#)];
    assert_eq!([&expected[..], &[json!(null), json!(null)]].concat(), defaults(&public).await);
    let full = r#"{text: "a", list: "internal", next: [{list: "b", any: {list: 1}}]}"#;
    let expected = ["1", "LOW", "SECRET", "[LOW, SECRET]", full, "{next: {level: SECRET}}", "SECRET"];
    assert_eq!(expected.map(|default| json!(default)).to_vec(), defaults(&admin).await);
    let result = run_for(&cortenql, &public, "{ search }").await;
    assert!(result["data"]["search"].as_str().unwrap().contains("internal"), "{result}");
}
