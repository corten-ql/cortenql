use crate::names::{enum_value_name, pascal_case, snake_case, ReservedNames};

#[test]
fn types_and_markers_are_in_pascal_case() {
    let names = ["film", "filmCount", "film_count", "Film", "URL", "_private", "a1", "_1", "__typename"];
    let expected = ["Film", "FilmCount", "FilmCount", "Film", "URL", "Private", "A1", "_1", "Typename"];
    assert_eq!(expected, names.map(pascal_case)[..]);
}

#[test]
fn functions_are_in_snake_case() {
    let names = ["film", "filmCount", "film_count", "Film", "URL", "htmlURL", "URLName", "a1B", "_private", "_1"];
    let expected = ["film", "film_count", "film_count", "film", "url", "html_url", "url_name", "a1_b", "private", "_1"];
    assert_eq!(expected, names.map(snake_case)[..]);
}

#[test]
fn enum_values_in_capitals_become_pascal_case() {
    let names = ["NEW_HOPE", "JEDI", "newHope", "New_hope", "V2"];
    assert_eq!(["NewHope", "Jedi", "NewHope", "NewHope", "V2"], names.map(enum_value_name)[..]);
}

#[test]
fn taken_and_reserved_names_get_underscores() {
    let mut reserved_names = ReservedNames::default();
    let names = ["film", "film", "film", "type", "Self", "builder"].map(|name| reserved_names.reserve(name.into()));
    assert_eq!(["film", "film_", "film__", "type_", "Self_", "builder_"], names[..]);
}
