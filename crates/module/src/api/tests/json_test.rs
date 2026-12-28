// Ported from JsonDomainTest.kt, GRTDomainTest.kt and JsonConvTest.kt
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::runtime::select::create_selections_from_text;

use super::starwars::*;
use super::*;
use crate::api::global_id::GlobalID;
use crate::api::input::InputObject;
use crate::api::json::*;
use crate::api::object::{EngineObjectRef, Object};
use crate::api::object_builder::ObjectBuilder;
use crate::api::reflect::GraphQLType;
use crate::api::scalars::BackingData;
use crate::api::selection_set::SelectionSet;

fn select<T: GraphQLType>(selections: &str) -> SelectionSet<T> {
    let schema = context().schema().clone();
    SelectionSet::of(vec![create_selections_from_text(&schema, T::NAME, selections, JsonMap::new()).unwrap()])
}

#[test]
fn objects_become_json_and_back() {
    let context = context();
    let luke = Human::builder(&context).id(GlobalID::new("1")).name(None).scores(vec![Some(vec![1]), None]);
    let film = Film::builder(&context).title("A").episode(Episode::Jedi).director_id(GlobalID::new("5"));
    let film = film.characters(vec![luke.build().unwrap().into()]).rating(1.5).notes(None).build().unwrap();
    let json = object_to_json(&context, film).unwrap();
    let [film_director, luke] = ["5", "1"].map(|id| context.global_id_string_for::<Human>(id));
    let expected = json!({
        "title": "A",
        "episode": "JEDI",
        "directorId": film_director,
        "characters": [{ "id": luke, "name": null, "scores": [[1], null], "__typename": "Human" }],
        "rating": 1.5,
        "notes": null,
        "__typename": "Film",
    });
    assert_eq!(expected, json);
    let copy: Film = object_from_json(&context, &json).unwrap();
    assert_eq!(Some(Episode::Jedi), copy.episode().unwrap());
    assert!(matches!(copy.characters().unwrap().unwrap()[..], [Character::Human(_)]));
    assert_eq!(expected, object_to_json(&context, copy).unwrap());
}

#[test]
fn backing_data_is_null_in_json_each_time() {
    let context = context();
    let notes = || BackingData::new(Notes(vec!["a".into()]));
    let film = Film::builder(&context).notes(notes()).sources(notes()).build().unwrap();
    let expected = json!({ "notes": null, "sources": null, "__typename": "Film" });
    let json = object_to_json(&context, film).unwrap();
    assert_eq!(expected, json);
    // A cache can read it and write it again.
    let copy: Film = object_from_json(&context, &json).unwrap();
    assert_eq!(expected, object_to_json(&context, copy).unwrap());
}

#[test]
fn all_scalars() {
    let json: JsonValue = serde_json::from_str(
        r#"{ "int": 1, "short": 2, "byte": 3, "long": 9007199254740993, "float": 1.5, "boolean": true, "string": "a",
        "id": "b", "date": "2024-02-29", "dateTime": "2024-02-29T12:00:00Z", "time": "12:00:00Z",
        "bigInteger": 123456789012345678901234567890, "bigDecimal": 0.12345678901234567890, "json": { "a": [1] } }"#,
    )
    .unwrap();
    let mut expected = map(json.clone());
    expected.insert("__typename".into(), json!("Scalars"));
    let scalars: Scalars = object_from_json(&context(), &json).unwrap();
    assert_eq!(Some(9007199254740993), scalars.long().unwrap());
    assert_eq!(JsonValue::Object(expected.clone()), object_to_json(&context(), scalars).unwrap());
    expected.insert("__typename".into(), json!("ScalarsInput"));
    let input: ScalarsInput = input_from_json(&context(), &json).unwrap();
    assert_eq!(&map(json), input.base().data());
    assert_eq!(JsonValue::Object(expected), input_to_json(&context(), &input).unwrap());
}

#[test]
fn interfaces_and_unions_need_the_type() {
    let read = |json: JsonValue| object_from_json::<SearchResult>(&context(), &json);
    let droid = read(json!({ "__typename": "Droid", "name": "R2" })).unwrap();
    assert!(matches!(droid, SearchResult::Droid(_)));
    assert_eq!(json!({ "name": "R2", "__typename": "Droid" }), object_to_json(&context(), droid).unwrap());
    assert_error("Cannot resolve concrete type for abstract type SearchResult", read(json!({ "name": "R2" })));
    assert_error("FilmEdge is not a possible type of SearchResult", read(json!({ "__typename": "FilmEdge" })));
}

#[test]
fn unknown_keys_are_ignored_and_wrong_values_fail() {
    let read = |json: JsonValue| object_from_json::<Film>(&context(), &json);
    let film = read(json!({ "nothing": 1, "title": "A" })).unwrap();
    assert_eq!(json!({ "title": "A", "__typename": "Film" }), object_to_json(&context(), film).unwrap());
    assert_error("Got an object of type Human for type Film", read(json!({ "__typename": "Human", "title": "A" })));
    let input = input_from_json::<ScalarsInput>(&context(), &json!({ "__typename": "Scalars" }));
    assert_error("Got an input of type \"Scalars\" for type ScalarsInput", input);
    assert_error("Got null value for non-null type String!", read(json!({ "title": null })));
    assert_error("Expected a String input", read(json!({ "title": 5 })));
    assert_error("for type Episode", read(json!({ "episode": "PREQUEL" })));
    assert_error("for type [Character!]", read(json!({ "characters": 5 })));
    assert_error("for type Human", read(json!({ "director": [] })));
    assert_error("Got null value for non-null type Film!", read(json!(null)));
    let reference = context().object_type("Film").unwrap();
    let empty = read(json!({})).unwrap();
    assert_eq!(&reference, empty.base().engine_object().object_type());
    assert!(matches!(empty.base().engine_object(), EngineObjectRef::Data(_)));
}

#[test]
fn selections_decide_the_keys() {
    let selections = select::<Film>(
        "name: title kind: type characters { n: name ... on Human { home: homeworld } ... on Droid { function } }",
    );
    let json = json!({
        "name": "A",
        "title": "not selected",
        "characters": [
            { "__typename": "Human", "n": "Luke", "home": "Tatooine", "function": "none" },
            { "__typename": "Droid", "n": "R2", "home": "none", "function": "astromech" },
        ],
    });
    let film = selected_object_from_json(&context(), &json, &selections).unwrap();
    assert_eq!(Some("A".to_owned()), film.get_alias(film::Title, "name").unwrap());
    assert_error("title", film.title());
    // Without the selections, `name` would be read as another field.
    assert_error("`name` of the Film is an alias", object_to_json(&context(), film.clone()));
    let expected = json!({
        "name": "A",
        "characters": [
            { "n": "Luke", "home": "Tatooine", "__typename": "Human" },
            { "n": "R2", "function": "astromech", "__typename": "Droid" },
        ],
        "__typename": "Film",
    });
    assert_eq!(expected, selected_object_to_json(&context(), film, &selections).unwrap());
}

/// A client can name one field like another one. If the engine took the value for that other field, it would skip the
/// access check of the first one.
#[test]
fn aliases_do_not_hide_which_field_it_is() {
    let selections = select::<Film>("title: type name: title rating");
    let json = json!({ "title": "secret", "name": "A", "rating": 1.5 });
    let film = selected_object_from_json(&context(), &json, &selections).unwrap();
    let EngineObjectRef::Data(data) = film.base().engine_object() else { panic!("is a reference") };
    let read = |field: &str| data.as_sync().unwrap().get_field(field, &JsonMap::new(), "").unwrap();
    let expected = [Some(json!("secret").into()), Some(json!("A").into()), Some(json!(1.5).into()), None];
    assert_eq!(expected, ["type", "title", "rating", "name"].map(read));

    let selections = select::<Film>("title: type");
    let film = selected_object_from_json(&context(), &json!({ "title": "secret" }), &selections).unwrap();
    let EngineObjectRef::Data(data) = film.base().engine_object() else { panic!("is a reference") };
    assert_eq!(None, data.as_sync().unwrap().get_field("title", &JsonMap::new(), "title").unwrap());
    // Nor does a resolver that reads the title.
    assert_error("the selection with this name is another field", film.title_or_throw());
}

/// A copy of an object can use an alias of a client for another field.
#[test]
fn an_alias_of_a_copy_can_be_another_field() {
    let selections = select::<Film>("other: title");
    let film = selected_object_from_json(&context(), &json!({ "other": "A" }), &selections).unwrap();
    let copy = |field: &str| {
        let mut copy = ObjectBuilder::<Film>::from_object(&film);
        copy.put_alias(field, "other", "B".to_owned());
        selected_object_to_json(&context(), copy.build().unwrap(), &selections).unwrap()
    };
    assert_eq!(json!({ "other": "B", "__typename": "Film" }), copy("title"));
    assert_eq!(json!({ "other": "A", "__typename": "Film" }), copy("type"));
}

/// The names in the selections are of a client. Whoever built the object did not know them.
#[test]
fn json_has_the_selected_field_under_each_alias() {
    let selections = select::<Film>("type: title title: type name: title");
    let film = Film::builder(&context()).title("A").type_("secret").build().unwrap();
    let json = selected_object_to_json(&context(), film, &selections).unwrap();
    assert_eq!(json!({ "type": "A", "title": "secret", "name": "A", "__typename": "Film" }), json);
}

/// Whoever builds the object does not set its type.
#[test]
fn the_type_can_have_aliases() {
    let selections = select::<Film>("kind: __typename title characters { __typename type: __typename }");
    let luke = Human::builder(&context()).name(None).build().unwrap();
    let film = Film::builder(&context()).title("A").characters(vec![luke.into()]).build().unwrap();
    let json = selected_object_to_json(&context(), film, &selections).unwrap();
    let characters = json!([{ "type": "Human", "__typename": "Human" }]);
    let expected = json!({ "kind": "Film", "title": "A", "characters": characters, "__typename": "Film" });
    assert_eq!(expected, json);
    let copy: Film = selected_object_from_json(&context(), &json, &selections).unwrap();
    assert_eq!(expected, selected_object_to_json(&context(), copy, &selections).unwrap());
}

/// Reading the JSON again would take the name of the film for its type.
#[test]
fn the_name_of_the_type_is_not_an_alias() {
    let selections = select::<Film>("__typename: title");
    let film = Film::builder(&context()).title("Human").build().unwrap();
    let expected = "`__typename` cannot be an alias of `title`";
    assert_error(expected, selected_object_to_json(&context(), film, &selections));
    let json = json!({ "__typename": "Film" });
    assert_error(expected, selected_object_from_json(&context(), &json, &selections));
}

/// The value was read without a currency, so it is not the price in any of them.
#[test]
fn a_field_that_was_selected_without_its_arguments_does_not_have_others() {
    let sdl = "extend type Query { film: Film } type Film { price(currency: String): Int }";
    let context = context_for(sdl);
    let schema = context.schema().clone();
    let select =
        |text| SelectionSet::of(vec![create_selections_from_text(&schema, "Film", text, JsonMap::new()).unwrap()]);
    let json = json!({ "price": 5, "__typename": "Film" });
    let film: Film = selected_object_from_json(&context, &json, &select("price")).unwrap();
    let write = |text| selected_object_to_json(&context, film.clone(), &select(text)).unwrap();
    assert_eq!(json, write("price"));
    assert_eq!(json!({ "p": 5, "__typename": "Film" }), write("p: price"));
    assert_eq!(json!({ "__typename": "Film" }), write("price(currency: \"EUR\")"));
}

/// A cache that keeps the price in one currency must not give it out as the price in another one.
#[test]
fn json_without_selections_does_not_lose_the_arguments() {
    let sdl = "extend type Query { film: Film }
        type Film { price(currency: String = \"EUR\"): Int rating(of: Int!): Float }";
    let context = context_for(sdl);
    let schema = context.schema().clone();
    let select =
        |text| SelectionSet::of(vec![create_selections_from_text(&schema, "Film", text, JsonMap::new()).unwrap()]);
    let film = |json, text| selected_object_from_json::<Film>(&context, &json, &select(text)).unwrap();
    let price = json!({ "price": 8, "__typename": "Film" });
    let none = json!({ "__typename": "Film" });

    // The default arguments are what the name of the field stands for, whether they were written or not.
    for text in ["price", "price(currency: \"EUR\")"] {
        let json = object_to_json(&context, film(price.clone(), text)).unwrap();
        assert_eq!(price, json);
        let restored: Film = object_from_json(&context, &json).unwrap();
        let write = |text| selected_object_to_json(&context, restored.clone(), &select(text)).unwrap();
        assert_eq!(price, write("price"));
        assert_eq!(price, write("price(currency: \"EUR\")"));
        assert_eq!(none, write("price(currency: \"USD\")"));
    }
    for (json, text) in [(price, "price(currency: \"USD\")"), (json!({ "rating": 1.5 }), "rating(of: 5)")] {
        assert_error("was selected with arguments", object_to_json(&context, film(json, text)));
    }

    // Whoever builds the object does not say which arguments the value is for.
    let built = Film::builder(&context).rating(1.5).build().unwrap();
    let json = object_to_json(&context, built).unwrap();
    assert_eq!(json!({ "rating": 1.5, "__typename": "Film" }), json);
    let restored: Film = object_from_json(&context, &json).unwrap();
    assert_eq!(Some(1.5), restored.rating().unwrap());
}

/// Only this field fails when the engine executes it.
#[test]
fn a_field_whose_arguments_are_not_valid_is_left_out() {
    let sdl = "extend type Query { film: Film } type Film { title: String rating(of: Int! = 1): Float }";
    let context = context_for(sdl);
    let schema = context.schema().clone();
    let text = "fragment Main on Film { title rating(of: $of) }";
    let selections = create_selections_from_text(&schema, "Film", text, map(json!({ "of": null }))).unwrap();
    let json = json!({ "title": "A", "rating": 1.5 });
    let film: Film = selected_object_from_json(&context, &json, &SelectionSet::of(vec![selections])).unwrap();
    assert_eq!(Some("A".to_owned()), film.title().unwrap());
    assert_error("rating", film.rating());
}

#[test]
fn the_same_field_can_be_selected_twice() {
    let selections = select::<Film>("a: director { name } b: director { homeworld }");
    let human = json!({ "name": "Luke", "homeworld": "Tatooine" });
    let film = selected_object_from_json(&context(), &json!({ "a": human, "b": human }), &selections).unwrap();
    let EngineObjectRef::Data(data) = film.base().engine_object() else { panic!("is a reference") };
    for (key, has_name) in [("a", true), ("b", false)] {
        let director = data.as_sync().unwrap().get_field("director", &JsonMap::new(), key).unwrap();
        let Some(EngineValue::Object(director)) = director else { panic!("{key} is missing") };
        assert_eq!(has_name, director.as_sync().unwrap().is_present("name"));
    }
    let expected = json!({
        "a": { "name": "Luke", "__typename": "Human" },
        "b": { "homeworld": "Tatooine", "__typename": "Human" },
        "__typename": "Film",
    });
    assert_eq!(expected, selected_object_to_json(&context(), film, &selections).unwrap());
    let mut other = ObjectBuilder::<Film>::new(&context());
    other.put_alias("title", "other", "A".to_owned());
    let json = selected_object_to_json(&context(), other.build().unwrap(), &selections).unwrap();
    assert_eq!(json!({ "__typename": "Film" }), json);
}

/// Only what the first of them selects used to be read, so the other fields were lost without an error.
#[test]
fn selections_of_an_interface_and_its_type_belong_together() {
    // The generated types are only used by name, so the interface can have one more field here.
    let sdl = "interface Character { friend: Human } extend type Query { hero: Character }
        type Human implements Character { friend: Human name: String homeworld: String }";
    let context = context_for(sdl);
    let schema = context.schema().clone();
    let (on_interface, on_type) = ("friend { name }", "... on Human { friend { homeworld } }");
    for text in [format!("{on_interface} {on_type}"), format!("{on_type} {on_interface}")] {
        let selections = create_selections_from_text(&schema, "Character", &text, JsonMap::new()).unwrap();
        let selections = SelectionSet::<Character>::of(vec![selections]);
        let friend = json!({ "name": "Luke", "homeworld": "Tatooine", "__typename": "Human" });
        let json = json!({ "friend": friend, "__typename": "Human" });
        let hero = selected_object_from_json(&context, &json, &selections).unwrap();
        assert_eq!(json, selected_object_to_json(&context, hero, &selections).unwrap(), "{text}");
    }
}

#[test]
fn inputs_become_json_and_back() {
    let nested = SearchFilter::builder(&context()).text(None).build().unwrap();
    let filter = SearchFilter::builder(&context()).text("a").nested(nested).build().unwrap();
    let json = input_to_json(&context(), &filter).unwrap();
    let nested = json!({ "text": null, "__typename": "SearchFilter" });
    assert_eq!(json!({ "text": "a", "nested": nested, "__typename": "SearchFilter" }), json);
    assert_eq!(filter, input_from_json(&context(), &json).unwrap());
    assert_error("Failed to init RenameById", input_from_json::<RenameById>(&context(), &json!({ "title": "a" })));
    let nested = json!({ "byId": { "title": "a" } });
    assert_error("Field RenameById.id is required", input_from_json::<RenameFilmInput>(&context(), &nested));
    assert_error("for type Episode", input_from_json::<SearchFilter>(&context(), &json!({ "episode": 5 })));
}
