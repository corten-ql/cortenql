// Ported from ObjectBaseTest.kt, ViaductObjectBuilderTest.kt, DynamicValueBuilderTypeCheckerTest.kt and
// EODBuilderWrapperTest.kt
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::exceptions::FieldErrorsException;
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_errors::exceptions::{ErroneousFieldException, FrameworkException, ResolverException, UsageException};
use cortenql_errors::throwable::CancellationException;

use super::starwars::*;
use super::*;
use crate::api::global_id::GlobalID;
use crate::api::object::{null_if_the_field_failed, to_object, EngineObjectRef, Object};
use crate::api::object_builder::ObjectBuilder;
use crate::api::scalars::BackingData;

/// A film as the engine gives it.
fn engine_film(fill: impl FnOnce(&mut EngineObjectDataBuilder)) -> Film {
    let film = context().object_type("Film").unwrap();
    let mut builder = EngineObjectDataBuilder::from(film);
    fill(&mut builder);
    to_object(&context(), EngineObjectRef::Data(builder.build())).unwrap()
}

#[test]
fn values_can_be_read_back() {
    let context = context();
    let luke = Human::builder(&context).id(context.global_id_for("1")).name("Luke").build().unwrap();
    let r2 = Droid::builder(&context).name("R2").build().unwrap();
    let film = Film::builder(&context)
        .id(context.global_id_for("4"))
        .title("A New Hope")
        .episode(Episode::NewHope)
        .director_id(GlobalID::new("5"))
        .director(luke)
        .characters(vec![r2.into()])
        .rating(8.5)
        .summary(None)
        .notes(BackingData::new(Notes(vec!["a".into()])))
        .build()
        .unwrap();
    assert_eq!("GlobalID(Film:4)", format!("{:?}", film.id_or_throw().unwrap()));
    assert_eq!(Some("A New Hope".to_owned()), film.title().unwrap());
    assert_eq!(Some(Episode::NewHope), film.episode().unwrap());
    assert_eq!("5", film.director_id().unwrap().unwrap().internal_id());
    assert_eq!("Luke", film.director().unwrap().unwrap().name().unwrap().unwrap());
    assert_eq!(Some(8.5), film.rating().unwrap());
    assert_eq!(None, film.summary_or_throw().unwrap());
    assert_eq!("a", film.notes().unwrap().unwrap().0[0]);
    let characters = film.characters().unwrap().unwrap();
    let [character] = &characters[..] else { panic!("one character") };
    assert_eq!(Some("R2".to_owned()), character.name().unwrap());
    assert!(matches!(character, Character::Droid(_)));
    assert_eq!("Droid", character.base().type_name());
}

/// A failed field reads as null, but only if the field itself is what failed.
#[test]
fn failed_fields() {
    let failed = |failure: Throwable| {
        null_if_the_field_failed(failure).map(|value: Option<()>| assert_eq!(None, value)).map_err(|e| e.to_string())
    };
    let plain = || Throwable::message("broken");
    let framework = |cause| FrameworkException::new("Film.title", Some(cause)).into();
    let resolver: Throwable = ResolverException::new(plain(), "Film.title").into();
    let errors: Throwable = ErroneousFieldException::new(Vec::new()).into();
    let raised: Throwable = FieldErrorsException { errors: Vec::new() }.into();
    for failure in [resolver, errors, raised] {
        assert_eq!(Ok(()), failed(failure.clone()));
        assert_eq!(Ok(()), failed(framework(failure)));
    }
    let usage: Throwable = UsageException::new("misuse", None).into();
    let cancelled: Throwable = CancellationException::new("stopped").into();
    for failure in [plain(), usage, cancelled] {
        assert!(failed(failure.clone()).is_err());
        assert!(failed(framework(failure)).is_err());
    }
}

#[test]
fn fields_that_were_not_set() {
    let film = Film::builder(&context()).title("A").build().unwrap();
    assert_error("episode", film.episode());
    assert_error("episode", film.episode_or_throw());
    assert_error("episode", film.get(film::Episode));
}

#[test]
fn aliases() {
    let mut builder = ObjectBuilder::<Film>::new(&context());
    builder.put("title", "A".to_owned());
    builder.put_alias("title", "other", "B".to_owned());
    let film = builder.build().unwrap();
    assert_eq!("A", film.get_or_throw(film::Title).unwrap());
    assert_eq!("B", film.get_alias_or_throw(film::Title, "other").unwrap());
    assert_eq!(Some("B".to_owned()), film.get_alias(film::Title, "other").unwrap());
    assert_error("missing", film.get_alias(film::Title, "missing"));
    // A client that asks for the type would get the title.
    let mut builder = ObjectBuilder::<Film>::new(&context());
    builder.put_alias("title", "type", "B".to_owned());
    assert_usage_error("type cannot be an alias of title, because Film has a field with that name", builder.build());
}

#[test]
fn both_kinds_of_getters_fail_for_values_of_a_wrong_type() {
    let film = engine_film(|film| {
        film.put("title", EngineValue::Null).put("type", json!(5)).put("episode", json!("PREQUEL"));
        film.put("characters", json!([null])).put("directorId", json!("nonsense"));
    });
    assert_usage_error("Got null value for non-null type String!", film.title_or_throw());
    assert_error("Film.type (CoercingException: Expected a String input, but it was a 'Integer')", film.type_());
    assert_error("PREQUEL", film.episode());
    assert_usage_error("Got null value for non-null type Character!", film.characters());
    assert_usage_error("Invalid GlobalID: \"nonsense\"", film.director_id());
}

#[test]
fn objects_of_another_type() {
    let human = context().object_type("Human").unwrap();
    let human = EngineObjectDataBuilder::from(human).build();
    let film = engine_film(|film| {
        film.put("director", EngineValue::Object(human.clone()));
        film.put("characters", EngineValue::List(vec![EngineValue::Object(human.clone())].into()));
    });
    assert!(film.director().unwrap().is_some());
    assert!(matches!(film.characters().unwrap().unwrap()[..], [Character::Human(_)]));
    let expected = "Expected value with GraphQL type Film, got Human";
    assert_error(expected, to_object::<Film>(&context(), EngineObjectRef::Data(human)));
    let film = engine_film(|it| {
        let film = engine_film(|_| ());
        it.put("characters", EngineValue::List(vec![EngineValue::from(film.base().engine_object().clone())].into()));
        it.put("director", json!("a"));
    });
    assert_error("Expected value to be a subtype of Character, got Film. If Film is one", film.characters());
    assert_error("Expected value to be an instance of EngineObjectData", film.director());
}

#[test]
fn the_first_wrong_value_is_the_error_of_the_builder() {
    let film = || Film::builder(&context());
    let put = |name: &str, value: JsonValue| film().put(name, value).build();
    assert_usage_error("Field nothing not found on type Film", put("nothing", json!(1)));
    assert_usage_error("Expected value of type String for field title", put("title", json!(1)));
    assert_usage_error("Got null builder value for non-null type String!", put("title", json!(null)));
    assert_usage_error("Invalid enum value 'X' for type Episode", put("episode", json!("X")));
    assert_usage_error("Expected value to be an instance of EngineObjectData", put("director", json!("a")));
    let droid = Droid::builder(&context()).build().unwrap();
    let expected = "Expected object of type Human for builder value, got Droid";
    assert_usage_error(expected, film().put("director", droid).build());
    assert_usage_error("Got non-list builder value", film().put("characters", 5).build());
    let wrong = vec![Film::builder(&context()).build().unwrap()];
    let expected = "Expected object of type Character for builder value, got Film";
    assert_usage_error(expected, film().put("characters", wrong).build());
    let two_errors = film().put("first", 1).title("a").put("second", 2).build();
    assert_usage_error("Field first not found", two_errors);
    assert!(put("episode", json!("JEDI")).is_ok());
}

#[test]
fn unions_accept_their_members() {
    let search = |value: Vec<JsonValue>| Query::builder(&context()).put("search", value).build();
    assert!(search(vec![]).is_ok());
    let droid = Droid::builder(&context()).name("R2").build().unwrap();
    let query = Query::builder(&context()).search(vec![SearchResult::from(droid)]).build().unwrap();
    assert!(matches!(query.search().unwrap().unwrap()[..], [SearchResult::Droid(_)]));
    let edge = FilmEdge::builder(&context()).build().unwrap();
    let expected = "Expected object of type SearchResult for builder value, got FilmEdge";
    assert_usage_error(expected, Query::builder(&context()).put("search", vec![edge]).build());
}

#[test]
fn the_running_schema_can_have_other_enum_values() {
    let context = context_for(&SDL.replace("  EMPIRE\n", "").replace("  JEDI\n", "  JEDI\n  SOLO\n"));
    assert_usage_error("Invalid enum value 'EMPIRE'", Film::builder(&context).episode(Episode::Empire).build());
    let film = Film::builder(&context).put("episode", json!("SOLO")).build().unwrap();
    assert_error("SOLO", film.episode());
}

#[test]
fn copies_keep_the_other_fields() {
    let film = Film::builder(&context()).title("A").type_("film").build().unwrap();
    let copy = film.to_builder().title("B").episode(Episode::Jedi).build().unwrap();
    let second = copy.to_builder().title("C").build().unwrap();
    let read = |film: &Film| (film.title_or_throw().unwrap(), film.type_().unwrap().unwrap());
    let expected = [("A", "film"), ("B", "film"), ("C", "film")].map(|(a, b)| (a.to_owned(), b.to_owned()));
    assert_eq!(expected, [&film, &copy, &second].map(read));
    assert_eq!(Some(Episode::Jedi), second.episode().unwrap());
    assert_error("episode", film.episode());
    assert_eq!(read(&film), read(&film.to_builder().build().unwrap()));
}

#[test]
fn null_is_a_mistake_for_required_fields_in_both_kinds_of_getters() {
    let film = engine_film(|film| {
        film.put("title", EngineValue::Null);
    });
    assert_usage_error("Got null value for non-null type String!", film.title());
    assert_usage_error("Got null value for non-null type String!", film.title_or_throw());
}
