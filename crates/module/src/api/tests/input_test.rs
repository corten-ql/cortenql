// Ported from InputLikeBaseTest.kt and InputTypeFactoryTest.kt
use cortenql_engine::api::global_id_codec::GlobalIdCodec;

use super::starwars::*;
use super::*;
use crate::api::global_id::GlobalId;
use crate::api::input::{from_data, Arguments, InputObject};
use crate::api::input_value::InputValue;

#[test]
fn defaults_are_only_for_missing_fields() {
    let filter = SearchFilter::builder(&context()).build().unwrap();
    assert_eq!(Some(Episode::Jedi), filter.episode().unwrap());
    assert_eq!(None, filter.text().unwrap());
    assert!(filter.is_present(search_filter::Episode));
    assert!(!filter.is_present(search_filter::Text));
    assert_eq!(&map(json!({})), &*filter.base().data);

    let filter = filter.to_builder().episode(None).text(None).build().unwrap();
    assert_eq!(None, filter.episode().unwrap());
    assert!(filter.is_present(search_filter::Text));
    assert_eq!(&map(json!({ "episode": null, "text": null })), &*filter.base().data);
}

#[test]
fn values_are_kept_in_their_internal_form() {
    let ids = vec![GlobalId::<Droid>::new("r2").cast()];
    let nested = SearchFilter::builder(&context()).text("b").build().unwrap();
    let filter = SearchFilter::builder(&context()).text("a").episode(Episode::Empire).ids(ids).nested(nested.clone());
    let filter = filter.build().unwrap();
    let id = context().global_id_string_for::<Droid>("r2");
    let expected = json!({ "text": "a", "episode": "EMPIRE", "ids": [id], "nested": { "text": "b" } });
    assert_eq!(&map(expected), &*filter.base().data);
    assert_eq!("GlobalId(Droid:r2)", format!("{:?}", filter.ids().unwrap().unwrap()[0]));
    assert_eq!(Some(nested), filter.nested().unwrap());
}

#[test]
fn required_fields() {
    let expected = "Failed to build RenameById";
    assert_usage_error(expected, RenameById::builder(&context()).title("a").build());
    assert_error("Failed to init RenameById", from_data::<RenameById>(&context(), map(json!({ "title": "a" }))));
    let null = json!({ "id": null, "title": "a" });
    assert_error("Failed to init RenameById", from_data::<RenameById>(&context(), map(null)));
    let arguments = QuerySearchArguments::builder(&context()).build();
    assert_usage_error("Failed to build Query_Search_Arguments", arguments);
}

#[test]
fn one_of_inputs_need_exactly_one_value() {
    let input = || RenameFilmInput::builder(&context());
    let by_id = RenameById::builder(&context()).id(GlobalId::new("1")).title("a").build().unwrap();
    assert!(input().title("a").build().is_ok());
    for wrong in [input(), input().title("a").by_id(by_id), input().title("a").by_id(None), input().title(None)] {
        assert_usage_error("Failed to build RenameFilmInput", wrong.build());
    }
}

#[test]
fn arguments_are_an_input_type_of_their_own() {
    let filter = SearchFilter::builder(&context()).build().unwrap();
    let arguments = QuerySearchArguments::builder(&context()).filter(filter).build().unwrap();
    assert_eq!(10, arguments.limit().unwrap());
    assert_eq!(map(json!({ "filter": {} })), arguments.to_data());
    let same = QuerySearchArguments::from_data(&context(), arguments.to_data().into()).unwrap();
    assert_eq!(arguments, same);
    assert_ne!(arguments, same.to_builder().limit(3).build().unwrap());
}

#[test]
fn wrong_values_fail_when_they_are_read() {
    let filter = from_data::<SearchFilter>(&context(), map(json!({ "text": 5, "ids": ["nonsense"], "nested": 1 })));
    let filter = filter.unwrap();
    assert_usage_error("Failed to parse value 5 for scalar type String", filter.text());
    assert_usage_error("Invalid GlobalID: \"nonsense\"", filter.ids());
    assert_usage_error("Got value 1 for input type SearchFilter", filter.nested());
    // The response has the error once for each object with the field.
    let filter = from_data::<SearchFilter>(&context(), map(json!({ "ids": ["?".repeat(100_000)] }))).unwrap();
    assert_usage_error(&format!("Invalid GlobalID: \"{}...\"", "?".repeat(200)), filter.ids());
}

#[test]
fn an_id_must_be_of_the_type_that_is_expected() {
    let text = |type_name: &str| GlobalIdCodec::serialize(&DefaultGlobalIdCodec, type_name, "1");
    let film = |type_name: &str| context().deserialize_global_id::<Film>(&text(type_name));
    assert_eq!(GlobalId::new("1"), film("Film").unwrap());
    for other in ["Droid", "Statistics", "Character", "Nothing"] {
        assert_usage_error(&format!("is an ID of the type {other} and not of Film"), film(other));
    }
    let character = |type_name: &str| context().deserialize_global_id::<Character>(&text(type_name));
    assert_eq!("Droid", character("Droid").unwrap().type_name());
    assert_usage_error("is an ID of the type Film and not of Character", character("Film"));

    // As a client sends it.
    let filter = from_data::<SearchFilter>(&context(), map(json!({ "ids": [text("Droid"), text("Film")] }))).unwrap();
    assert_usage_error("is an ID of the type Film", filter.ids());
}

#[test]
fn ids_survive_any_text() {
    for text in ["", " ", "a:b", "é", "a%3Ab", &"x".repeat(1000)] {
        let id = context().global_id_for::<Film>(text);
        assert_eq!(id, context().deserialize_global_id(&context().serialize_global_id(&id)).unwrap());
    }
}

#[test]
fn enums_by_name() {
    use crate::api::enums::Enum;
    assert_eq!("NEW_HOPE", Episode::NewHope.name());
    assert_eq!(["NEW_HOPE", "EMPIRE", "JEDI"], Episode::VALUES.iter().map(|(name, _)| *name).collect::<Vec<_>>()[..]);
    assert_eq!(json!("JEDI"), Episode::Jedi.to_json(&context()).unwrap());
}
