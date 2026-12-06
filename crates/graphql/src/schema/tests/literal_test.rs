use crate::schema::literal::{EnumLiteral, FloatLiteral, IntLiteral, Literal};

fn int(text: &str) -> Literal {
    Literal::Int(IntLiteral::new(text).unwrap())
}
fn string(text: &str) -> Literal {
    Literal::String(text.into())
}
fn object(fields: &[(&str, Literal)]) -> Literal {
    Literal::Object(fields.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect())
}

#[test]
fn strings_are_quoted_and_escaped() {
    for (text, expected) in [
        ("hello", r#""hello""#),
        ("", r#""""#),
        ("say \"hi\"", r#""say \"hi\"""#),
        ("path\\to", r#""path\\to""#),
        ("a\nb\rc\td", r#""a\nb\rc\td""#),
        ("a\u{8}b\u{c}c", r#""a\bb\fc""#),
        ("ctrl\u{1}char", r#""ctrl\u0001char""#),
        ("日本語", r#""日本語""#),
    ] {
        assert_eq!(string(text).to_string(), expected);
        assert_eq!(string(text).as_str(), Some(text));
    }
}

#[test]
fn numbers_keep_their_text() {
    for text in ["0", "1", "42", "-1", "-42", "123456789012345678901234567890"] {
        assert_eq!(int(text).to_string(), text);
    }
    for text in ["0.0", "3.14159", "-1.5", "1e10", "1E10", "1e+10", "1e-10", "1.5e10", "-1.5E-10"] {
        assert_eq!(FloatLiteral::new(text).unwrap().as_str(), text);
    }
    assert_ne!(FloatLiteral::new("3.14").unwrap(), FloatLiteral::new("3.140").unwrap());
}

#[test]
fn malformed_literals_are_rejected() {
    for text in ["01", "007", "-01", "", "-", "abc", "1.5", "1e10", "+1", "1+2", "٣"] {
        assert!(IntLiteral::new(text).is_err(), "{text}");
    }
    for text in ["01.0", "-01.5", "42", "-42", "0", "", "abc", ".5", "1.", "e10", "1e", "1.5e+", "1.5x"] {
        assert!(FloatLiteral::new(text).is_err(), "{text}");
    }
    for text in ["true", "false", "null", "123start", "has-dash", "has.dot", "has space", ""] {
        assert!(EnumLiteral::new(text).is_err(), "{text}");
    }
}

#[test]
fn enum_values_are_names() {
    for text in ["RED", "Status", "_private", "Field123", "_123"] {
        assert_eq!(Literal::Enum(EnumLiteral::new(text).unwrap()).to_string(), text);
    }
}

#[test]
fn lists_and_objects_are_written_in_graphql_syntax() {
    let list = Literal::List(vec![int("1"), int("2")]);
    for (literal, expected) in [
        (Literal::Null, "null"),
        (Literal::Boolean(true), "true"),
        (Literal::Boolean(false), "false"),
        (Literal::List(vec![]), "[]"),
        (Literal::List(vec![Literal::List(vec![string("a")])]), r#"[["a"]]"#),
        (object(&[]), "{}"),
        (object(&[("nested", object(&[("a", string("b"))]))]), r#"{nested: {a: "b"}}"#),
        (object(&[("list", list), ("flag", Literal::Boolean(true))]), "{list: [1, 2], flag: true}"),
    ] {
        assert_eq!(literal.to_string(), expected);
    }
}

#[test]
fn kinds_of_literals_are_never_equal() {
    let float = Literal::Float(FloatLiteral::new("1.0").unwrap());
    assert_ne!(int("1"), string("1"));
    assert_ne!(int("1"), float);
    assert_ne!(string("1.0"), float);
    assert_ne!(Literal::Enum(EnumLiteral::new("A").unwrap()), string("A"));
}
