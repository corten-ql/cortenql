// Ported from the tests in `demoapps/starwars`. They send HTTP requests to the router.
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use cortenql::{GlobalIDCodec, GlobalIDCodecDefault};
use serde_json::{json, Value};
use tower::ServiceExt;

struct App(Router);
impl App {
    async fn new() -> Self {
        Self(crate::server::router().await.unwrap_or_else(|error| panic!("{error}")))
    }
    async fn send(&self, method: &str, path: &str, access: Option<&str>, body: String) -> (StatusCode, String) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json");
        if let Some(access) = access {
            request = request.header("security-access", access);
        }
        let response = self.0.clone().oneshot(request.body(Body::from(body)).unwrap()).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }
    async fn result(&self, path: &str, access: Option<&str>, query: &str) -> Value {
        let (status, body) = self.send("POST", path, access, json!({ "query": query }).to_string()).await;
        assert_eq!(StatusCode::OK, status, "{query}");
        serde_json::from_str(&body).unwrap()
    }
    async fn data_with(&self, path: &str, access: Option<&str>, query: &str) -> Value {
        let mut result = self.result(path, access, query).await;
        assert!(result.get("errors").is_none(), "{query}: {result}");
        result["data"].take()
    }
    async fn data(&self, query: &str) -> Value {
        self.data_with("/graphql", None, query).await
    }
    async fn admin(&self, query: &str) -> Value {
        self.data_with("/graphql", Some("admin"), query).await
    }
    /// The message of the only error. The field must be null.
    async fn error(&self, access: Option<&str>, query: &str) -> String {
        let result = self.result("/graphql", access, query).await;
        let errors = result["errors"].as_array().unwrap_or_else(|| panic!("{query}: {result}"));
        assert_eq!(1, errors.len(), "{errors:?}");
        let data = result["data"].as_object();
        assert!(data.is_none_or(|data| data.values().all(Value::is_null)), "{result}");
        errors[0]["message"].as_str().unwrap().to_owned()
    }
    async fn create(&self, name: &str) -> Value {
        self.admin(&create(name, &id("Planet", "6"), &id("Species", "2"))).await["createCharacter"].take()
    }
}
fn id(type_name: &str, id: &str) -> String {
    GlobalIDCodecDefault.serialize(type_name, id)
}
fn create(name: &str, homeworld: &str, species: &str) -> String {
    format!(
        "mutation {{ createCharacter(input: {{
            name: \"{name}\" birthYear: \"200BBY\" eyeColor: \"blue\" gender: \"male\" hairColor: \"brown\"
            height: 228 mass: 112 homeworldId: \"{homeworld}\" speciesId: \"{species}\"
        }}) {{
            id name birthYear eyeColor gender hairColor height mass displayName displaySummary
            homeworld {{ name }} species {{ name }}
        }} }}"
    )
}
fn node(type_name: &str, internal_id: &str, fields: &str) -> String {
    format!("{{ node(id: \"{}\") {{ ... on {type_name} {{ {fields} }} }} }}", id(type_name, internal_id))
}

#[tokio::test]
async fn nodes_of_all_types() {
    let app = App::new().await;
    for (type_name, fields, expected) in [
        (
            "Character",
            "name birthYear eyeColor gender hairColor height mass homeworld { name } species { name }",
            json!({
                "name": "Luke Skywalker", "birthYear": "19BBY", "eyeColor": "blue", "gender": "male",
                "hairColor": "blond", "height": 172, "mass": 77.0,
                "homeworld": { "name": "Tatooine" }, "species": { "name": "Human" },
            }),
        ),
        (
            "Film",
            "title episodeID director producers releaseDate",
            json!({
                "title": "A New Hope", "episodeID": 4, "director": "George Lucas",
                "producers": ["Gary Kurtz", "Rick McCallum"], "releaseDate": "1977-05-25",
            }),
        ),
        (
            "Planet",
            "name diameter rotationPeriod climates terrains",
            json!({
                "name": "Tatooine", "diameter": 10465, "rotationPeriod": 23, "climates": ["arid"],
                "terrains": ["desert"],
            }),
        ),
        (
            "Species",
            "name classification designation averageLifespan homeworld { name }",
            json!({
                "name": "Human", "classification": "mammal", "designation": "sentient", "averageLifespan": 120,
                "homeworld": { "name": "Earth" },
            }),
        ),
        (
            "Starship",
            "name model length MGLT",
            json!({
                "name": "Millennium Falcon", "model": "YT-1300 light freighter", "length": 34.37, "MGLT": 75,
            }),
        ),
        (
            "Vehicle",
            "name model vehicleClass",
            json!({ "name": "Speeder bike", "model": "74-Z speeder bike", "vehicleClass": "speeder" }),
        ),
    ] {
        assert_eq!(json!({ "node": expected }), app.data(&node(type_name, "1", fields)).await);
        let with_id = app.data(&node(type_name, "1", "id created edited")).await;
        assert_eq!(id(type_name, "1"), with_id["node"]["id"]);
        assert!(with_id["node"]["created"].is_string() && with_id["node"]["edited"].is_string());
        let error = app.error(None, &node(type_name, "invalid", "id")).await;
        assert!(error.contains("not found"), "{error}");
    }
    let ids = ["Character", "Film", "Planet"].map(|name| id(name, "1"));
    let query = format!(
        "{{ nodes(ids: {ids:?}) {{ ... on Character {{ name }} ... on Film {{ title }} ... on Planet {{ name }} }} }}"
    );
    let expected = json!([{ "name": "Luke Skywalker" }, { "title": "A New Hope" }, { "name": "Tatooine" }]);
    assert_eq!(expected, app.data(&query).await["nodes"]);
}

#[tokio::test]
async fn lists_with_a_limit() {
    let app = App::new().await;
    for (field, size) in [
        ("allCharacters", 5),
        ("allFilms", 3),
        ("allPlanets", 6),
        ("allSpecies", 2),
        ("allStarships", 2),
        ("allVehicles", 1),
    ] {
        for (arguments, expected) in [("", size), ("(limit: 1)", 1), ("(limit: 0)", 0)] {
            let data = app.data(&format!("{{ {field}{arguments} {{ id }} }}")).await;
            assert_eq!(expected, data[field].as_array().unwrap().len(), "{field}{arguments}");
        }
    }
    assert!(app.error(None, "{ allFilms(limit: -1) { id } }").await.contains("must not be negative"));
}

#[tokio::test]
async fn characters_can_be_searched() {
    let app = App::new().await;
    let by_id = format!("byId: \"{}\"", id("Character", "3"));
    for (search, expected) in [
        ("byName: \"luke\"", json!({ "name": "Luke Skywalker" })),
        ("byBirthYear: \"57BBY\"", json!({ "name": "Obi-Wan Kenobi" })),
        (&by_id, json!({ "name": "Han Solo" })),
        ("byName: \"Nobody\"", Value::Null),
    ] {
        let data = app.data(&format!("{{ searchCharacter(search: {{ {search} }}) {{ name }} }}")).await;
        assert_eq!(expected, data["searchCharacter"], "{search}");
    }
}

#[tokio::test]
async fn computed_fields_of_characters() {
    let app = App::new().await;
    let fields = "displayName displaySummary appearanceDescription isAdult filmCount richSummary
        basic: characterProfile full: characterProfile(includeDetails: true)
        stats: characterStats(minAge: 10, maxAge: 100) anyStats: characterStats
        name: formattedDescription detailed: formattedDescription(format: \"detailed\")
        year: formattedDescription(format: \"year-only\") looks: formattedDescription(format: \"appearance-only\")";
    let expected = json!({
        "displayName": "Luke Skywalker",
        "displaySummary": "Luke Skywalker (19BBY)",
        "appearanceDescription": "Luke Skywalker has blue eyes and blond hair",
        "isAdult": false,
        "filmCount": 3,
        "richSummary": "Luke Skywalker (19BBY) from Tatooine, appears in 3 films",
        "basic": "Character Profile: Luke Skywalker (basic info only)",
        "full": "Character Profile: Luke Skywalker, Born: 19BBY, Height: 172cm, Mass: 77.0kg",
        "stats": "Stats for Luke Skywalker (Age range: 10-100), Born: 19BBY, Height: 172cm, Species: Human",
        "anyStats": "Stats for Luke Skywalker (Age range: null-null), Born: 19BBY, Height: 172cm, Species: Human",
        "name": "Luke Skywalker",
        "detailed": "Luke Skywalker (born 19BBY) - blue eyes, blond hair",
        "year": "Luke Skywalker (born 19BBY)",
        "looks": "Luke Skywalker - blue eyes, blond hair",
    });
    assert_eq!(expected, app.data(&node("Character", "1", fields)).await["node"]);
    assert_eq!(json!({ "isAdult": true }), app.data(&node("Character", "4", "isAdult")).await["node"]);
    for (birth_year, is_adult) in [("\"41.9 BBY\"", json!(true)), ("\"unknown\"", Value::Null), ("null", Value::Null)] {
        let create =
            format!("mutation {{ createCharacter(input: {{ name: \"a\", birthYear: {birth_year} }}) {{ isAdult }} }}");
        assert_eq!(is_adult, app.admin(&create).await["createCharacter"]["isAdult"], "{birth_year}");
    }
}

#[tokio::test]
async fn computed_fields_of_films() {
    let app = App::new().await;
    let fields = "displayTitle summary characterCountSummary dataSource productionDetails { title director }
        characters(limit: 2) { name } planets { name } species { name }";
    let expected = json!({
        "displayTitle": "The Empire Strikes Back",
        "summary": "Episode 5: The Empire Strikes Back (Directed by Irvin Kershner)",
        "characterCountSummary": "The Empire Strikes Back features 5 main characters",
        "dataSource": "film-archive-service:2",
        "productionDetails": { "title": "The Empire Strikes Back", "director": "Irvin Kershner" },
        "characters": [{ "name": "Luke Skywalker" }, { "name": "Princess Leia" }],
        "planets": [{ "name": "Tatooine" }, { "name": "Alderaan" }, { "name": "Corellia" }, { "name": "Stewjon" }],
        "species": [{ "name": "Human" }],
    });
    assert_eq!(expected, app.data(&node("Film", "2", fields)).await["node"]);
}

#[tokio::test]
async fn several_objects_are_resolved_at_once() {
    let app = App::new().await;
    let query = "{ allCharacters(limit: 3) { richSummary filmCount homeworld { name } species { name } } }";
    let character = |summary: &str, homeworld: &str| {
        json!({
            "richSummary": format!("{summary} from {homeworld}, appears in 3 films"), "filmCount": 3,
            "homeworld": { "name": homeworld }, "species": { "name": "Human" },
        })
    };
    let expected = json!([
        character("Luke Skywalker (19BBY)", "Tatooine"),
        character("Princess Leia (19BBY)", "Alderaan"),
        character("Han Solo (29BBY)", "Corellia"),
    ]);
    assert_eq!(expected, app.data(query).await["allCharacters"]);

    let films = app.data("{ allFilms(limit: 2) { mainCharacters { name } } }").await;
    let names = ["Luke Skywalker", "Princess Leia", "Han Solo", "Darth Vader", "Obi-Wan Kenobi"];
    let film = json!({ "mainCharacters": names.map(|name| json!({ "name": name })) });
    assert_eq!(json!([film, film]), films["allFilms"]);
}

/// Goes back and forth between the two modules.
#[tokio::test]
async fn objects_of_both_modules() {
    let app = App::new().await;
    let query = "{ allPlanets(limit: 1) {
        dataSource films(limit: 1) { title } residents { name homeworld { name residents(limit: 1) { name } } }
    } }";
    let homeworld = json!({ "name": "Tatooine", "residents": [{ "name": "Luke Skywalker" }] });
    let expected = json!([{
        "dataSource": "universe-catalog-db:1",
        "films": [{ "title": "A New Hope" }],
        "residents": [
            { "name": "Luke Skywalker", "homeworld": homeworld }, { "name": "Darth Vader", "homeworld": homeworld },
        ],
    }]);
    assert_eq!(expected, app.data(query).await["allPlanets"]);
}

/// Starts in the other module: a film, its planets, their films, and the characters of those with their planet.
#[tokio::test]
async fn from_films_to_planets_and_back() {
    let app = App::new().await;
    let query = "{ allFilms(limit: 1) { title planets(limit: 1) { name films(limit: 1) {
        title characters(limit: 1) { name homeworld { name } }
    } } } }";
    let characters = json!([{ "name": "Luke Skywalker", "homeworld": { "name": "Tatooine" } }]);
    let expected = json!([{
        "title": "A New Hope",
        "planets": [{ "name": "Tatooine", "films": [{ "title": "A New Hope", "characters": characters }] }],
    }]);
    assert_eq!(expected, app.data(query).await["allFilms"]);
}

/// Resolvers share the cast of a film through a field that is in no schema of a client.
#[tokio::test]
async fn backing_data_is_not_for_clients() {
    let app = App::new().await;
    for path in ["/graphql", "/extras/graphql"] {
        let result = app.result(path, Some("admin"), "{ allFilms(limit: 1) { castData } }").await;
        let message = result["errors"][0]["message"].as_str().unwrap_or_else(|| panic!("{path}: {result}"));
        assert!(message.contains("castData") && message.contains("Film"), "{message}");
        let fields = app.data_with(path, None, r#"{ __type(name: "Film") { fields { name } } }"#).await;
        let fields = fields["__type"]["fields"].as_array().unwrap().clone();
        assert!(fields.iter().any(|field| field["name"] == "characterCountSummary"), "{fields:?}");
        assert!(fields.iter().all(|field| field["name"] != "castData"), "{fields:?}");
    }
    // The field that is computed from it works.
    let summary = app.data("{ allFilms(limit: 1) { characterCountSummary } }").await;
    assert!(summary["allFilms"][0]["characterCountSummary"].is_string(), "{summary}");
}

/// The first field of each node, whether there are a next and a previous page, and the outer cursors.
async fn page(app: &App, field: &str, arguments: &str, name: &str) -> (Vec<String>, bool, bool, [String; 2]) {
    let query = format!(
        "{{ {field}{arguments} {{ edges {{ cursor node {{ {name} }} }}
            pageInfo {{ hasNextPage hasPreviousPage startCursor endCursor }} }} }}"
    );
    let connection = app.data(&query).await[field].take();
    let (edges, info) = (connection["edges"].as_array().unwrap(), &connection["pageInfo"]);
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let cursors = [text(&info["startCursor"]), text(&info["endCursor"])];
    let outer = [edges.first().unwrap(), edges.last().unwrap()].map(|edge| text(&edge["cursor"]));
    assert_eq!(outer, cursors);
    let names = edges.iter().map(|edge| text(&edge["node"][name])).collect();
    (names, info["hasNextPage"] == true, info["hasPreviousPage"] == true, cursors)
}

#[tokio::test]
async fn pages_forwards() {
    let app = App::new().await;
    for (field, name, first, second) in [
        (
            "allCharactersConnection",
            "name",
            ["Luke Skywalker", "Princess Leia"].as_slice(),
            ["Han Solo", "Darth Vader"].as_slice(),
        ),
        ("allFilmsConnection", "title", &["A New Hope", "The Empire Strikes Back"], &["Return of the Jedi"]),
        ("allStarshipsConnection", "name", &["Millennium Falcon"], &["X-wing"]),
        ("allSpeciesConnection", "name", &["Human"], &["Wookiee"]),
    ] {
        let size = first.len();
        let (names, has_next, has_previous, [_, end]) = page(&app, field, &format!("(first: {size})"), name).await;
        assert_eq!((first.to_vec(), true, false), (names.iter().map(String::as_str).collect(), has_next, has_previous));
        let arguments = format!("(first: {size}, after: \"{end}\")");
        let (names, has_next, has_previous, _) = page(&app, field, &arguments, name).await;
        let has_more = field == "allCharactersConnection";
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!((second.to_vec(), has_more, true), (names, has_next, has_previous), "{field}");
    }
    assert_eq!(5, page(&app, "allCharactersConnection", "", "name").await.0.len());
    let [cursor, _] = page(&app, "allSpeciesConnection", "(first: 1)", "name").await.3;
    let all = format!("(first: {}, after: \"{cursor}\")", i32::MAX);
    let (names, has_next, ..) = page(&app, "allSpeciesConnection", &all, "name").await;
    assert_eq!((vec!["Wookiee".to_owned()], false), (names, has_next));
    let films = app.data("{ allFilmsConnection(first: 1) { totalCount } }").await;
    assert_eq!(3, films["allFilmsConnection"]["totalCount"]);
}

#[tokio::test]
async fn pages_backwards() {
    let app = App::new().await;
    for (field, size, last, before) in [
        (
            "allPlanetsConnection",
            3,
            ["Stewjon", "Earth", "Kashyyyk"].as_slice(),
            ["Tatooine", "Alderaan", "Corellia"].as_slice(),
        ),
        ("allSpeciesConnection", 1, &["Wookiee"], &["Human"]),
    ] {
        let (names, has_next, has_previous, [start, _]) = page(&app, field, &format!("(last: {size})"), "name").await;
        assert_eq!((last.to_vec(), false, true), (names.iter().map(String::as_str).collect(), has_next, has_previous));
        let arguments = format!("(last: {size}, before: \"{start}\")");
        let (names, has_next, has_previous, _) = page(&app, field, &arguments, "name").await;
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        assert_eq!((before.to_vec(), true, false), (names, has_next, has_previous), "{field}");
    }
}

#[tokio::test]
async fn admins_can_change_characters() {
    let app = App::new().await;
    let mut created = app.create("Chewbacca").await;
    let id_text = created["id"].take();
    let expected = json!({
        "id": null, "name": "Chewbacca", "birthYear": "200BBY", "eyeColor": "blue", "gender": "male",
        "hairColor": "brown", "height": 228, "mass": 112.0, "displayName": "Chewbacca",
        "displaySummary": "Chewbacca (200BBY)", "homeworld": { "name": "Kashyyyk" }, "species": { "name": "Wookiee" },
    });
    assert_eq!(expected, created);

    let rename = format!("mutation {{ updateCharacterName(id: {id_text}, name: \"Chewie\") {{ name }} }}");
    assert_eq!(json!({ "updateCharacterName": { "name": "Chewie" } }), app.admin(&rename).await);
    let rename = format!("mutation {{ renameCharacterSummary(id: {id_text}, name: \"Hero\") }}");
    assert_eq!(json!({ "renameCharacterSummary": "Hero (200BBY)" }), app.admin(&rename).await);

    let film = id("Film", "1");
    let add = format!(
        "mutation {{ addCharacterToFilm(input: {{ filmId: \"{film}\" characterId: {id_text} }}) {{
            film {{ title characters {{ name }} }} character {{ name filmCount }}
        }} }}"
    );
    let payload = app.admin(&add).await["addCharacterToFilm"].take();
    assert_eq!(json!({ "name": "Hero", "filmCount": 1 }), payload["character"]);
    assert_eq!(
        ("A New Hope", 6),
        (payload["film"]["title"].as_str().unwrap(), payload["film"]["characters"].as_array().unwrap().len(),)
    );

    let delete = format!("mutation {{ deleteCharacter(id: {id_text}) }}");
    assert_eq!(json!({ "deleteCharacter": true }), app.admin(&delete).await);
    let count = node("Film", "1", "characterCountSummary");
    let expected = json!({ "characterCountSummary": "A New Hope features 5 main characters" });
    assert_eq!(expected, app.data(&count).await["node"]);
    let error = app.error(Some("admin"), &delete).await;
    assert!(error.contains("Character with ID 6 not found"), "{error}");
    assert_eq!(id("Character", "7"), app.create("Lando").await["id"]);
}

#[tokio::test]
async fn the_residents_of_a_planet_change_with_the_characters() {
    let app = App::new().await;
    let delete = format!("mutation {{ deleteCharacter(id: \"{}\") }}", id("Character", "1"));
    app.admin(&delete).await;
    app.create("Chewbacca").await;
    let planet = |id| node("Planet", id, "residents { name }");
    let residents = json!({ "residents": [{ "name": "Darth Vader" }] });
    assert_eq!(residents, app.data(&planet("1")).await["node"]);
    let residents = json!({ "residents": [{ "name": "Chewbacca" }] });
    assert_eq!(residents, app.data(&planet("6")).await["node"]);
}

#[tokio::test]
async fn other_clients_cannot_change_anything() {
    let app = App::new().await;
    let (luke, film) = (id("Character", "1"), id("Film", "1"));
    let mutations = [
        create("Chewbacca", &id("Planet", "6"), &id("Species", "2")),
        format!("mutation {{ updateCharacterName(id: \"{luke}\", name: \"a\") {{ name }} }}"),
        format!("mutation {{ renameCharacterSummary(id: \"{luke}\", name: \"a\") }}"),
        format!("mutation {{ deleteCharacter(id: \"{luke}\") }}"),
        format!(
            "mutation {{ addCharacterToFilm(input: {{ filmId: \"{film}\" characterId: \"{luke}\" }}) {{
                film {{ id }}
            }} }}"
        ),
    ];
    for mutation in &mutations {
        for access in [None, Some("user")] {
            let error = app.error(access, mutation).await;
            assert!(error.contains("Insufficient permissions!"), "{error}");
        }
    }
    let names = ["Luke Skywalker", "Princess Leia", "Han Solo", "Darth Vader", "Obi-Wan Kenobi"];
    let expected = json!(names.map(|name| json!({ "name": name })));
    assert_eq!(expected, app.data("{ allCharacters { name } }").await["allCharacters"]);
}

#[tokio::test]
async fn invalid_changes() {
    let app = App::new().await;
    let add = |film: &str, character: &str| {
        let (film, character) = (id("Film", film), id("Character", character));
        format!(
            "mutation {{ addCharacterToFilm(input: {{ filmId: \"{film}\" characterId: \"{character}\" }}) {{
                film {{ id }}
            }} }}"
        )
    };
    let unknown = id("Character", "9999");
    for (mutation, expected) in [
        (create("a", &id("Planet", "5"), "invalid-speciesId"), "Invalid GlobalID"),
        (create("a", "invalid-homeworldId", &id("Species", "2")), "Invalid GlobalID"),
        (
            format!("mutation {{ updateCharacterName(id: \"{unknown}\", name: \"a\") {{ id }} }}"),
            "Character with ID 9999 not found",
        ),
        (format!("mutation {{ deleteCharacter(id: \"{unknown}\") }}"), "Character with ID 9999 not found"),
        (add("9999", "1"), "Film with ID 9999 not found"),
        (add("1", "9999"), "Character with ID 9999 not found"),
        (add("1", "01"), "Character with ID 01 not found"),
        (add("1", "1"), "Character with ID 1 is already in film with ID 1"),
        (create("a", &id("Character", "6"), &id("Species", "2")), "is an ID of the type Character and not of Planet"),
    ] {
        let error = app.error(Some("admin"), &mutation).await;
        assert!(error.contains(expected), "{error}");
    }
}

#[tokio::test]
async fn a_query_within_a_query() {
    let app = App::new().await;
    for (name, expected) in [("Luke", json!("Luke Skywalker (19BBY)")), ("Nobody", Value::Null)] {
        let data = app.data(&format!("{{ characterSummaryByName(name: \"{name}\") }}")).await;
        assert_eq!(expected, data["characterSummaryByName"]);
    }
}

#[tokio::test]
async fn extra_fields_are_only_on_their_route() {
    let app = App::new().await;
    let query = node("Species", "1", "name culturalNotes rarityLevel specialAbilities technologicalLevel");
    let expected = json!({
        "name": "Human",
        "culturalNotes": "Diverse species with strong adaptability and technological advancement",
        "rarityLevel": "Common",
        "specialAbilities": ["Force sensitivity (rare)", "Adaptability", "Innovation"],
        "technologicalLevel": "Advanced",
    });
    assert_eq!(expected, app.data_with("/extras/graphql", None, &query).await["node"]);
    let result = app.result("/graphql", None, &query).await;
    assert!(result["errors"].to_string().contains("Field 'culturalNotes' in type 'Species' is undefined"));

    let fields = "{ __type(name: \"Species\") { fields { name } } }";
    for (path, is_visible) in [("/graphql", false), ("/extras/graphql", true)] {
        let fields = app.data_with(path, None, fields).await["__type"]["fields"].to_string();
        assert_eq!((true, is_visible), (fields.contains("language"), fields.contains("culturalNotes")), "{path}");
    }
}

#[tokio::test]
async fn requests_that_are_not_graphql() {
    let app = App::new().await;
    for (method, body, expected) in [
        ("POST", json!({ "query": "{ thisFieldDoesNotExist }" }).to_string(), StatusCode::OK),
        ("POST", "this is not json".into(), StatusCode::BAD_REQUEST),
        ("POST", json!({ "operationName": "Hello" }).to_string(), StatusCode::BAD_REQUEST),
        ("PUT", json!({ "query": "{ __typename }" }).to_string(), StatusCode::METHOD_NOT_ALLOWED),
    ] {
        assert_eq!(expected, app.send(method, "/graphql", None, body).await.0);
    }
    let request = json!({
        "query": "query A { __typename } query B($name: String!) { characterSummaryByName(name: $name) }",
        "operationName": "B", "variables": { "name": "Leia" },
    });
    let (_, body) = app.send("POST", "/graphql", None, request.to_string()).await;
    assert!(body.contains("Princess Leia (19BBY)"), "{body}");
}

#[tokio::test]
async fn graphiql_is_served() {
    let app = App::new().await;
    for (path, texts) in [
        ("/graphiql", ["GraphiQL - Star Wars", "query StarWarsCharacters"]),
        ("/js/jsx-loader.js", ["loadJSX", ""]),
        ("/js/global-id-plugin.jsx", ["createGlobalIdPlugin", ""]),
    ] {
        let (status, body) = app.send("GET", path, None, String::new()).await;
        assert_eq!(StatusCode::OK, status);
        assert!(texts.iter().all(|text| body.contains(text)), "{path}");
    }
}

/// The browser of somebody who visits a website sends its requests with the name of the website.
#[tokio::test]
async fn other_hosts_are_refused() {
    let router = App::new().await.0;
    for (host, status) in [("127.0.0.1:8080", StatusCode::OK), ("evil.example:8080", StatusCode::FORBIDDEN)] {
        let request = Request::get("/graphiql").header("host", host).body(Body::empty()).unwrap();
        assert_eq!(status, router.clone().oneshot(request).await.unwrap().status(), "{host}");
    }
}
