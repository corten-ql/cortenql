use super::{get, schema};
use crate::viaduct_schema::TypeExpr;

/// Every combination of wrappers for lists up to three deep, such as `[[T!]]!`.
fn all_wrapped_types() -> Vec<(String, String)> {
    let mut all = vec![];
    for depth in 0..=3usize {
        for nullability in 0..1 << (depth + 1) {
            let wrappers: String =
                (0..=depth).rev().map(|i| if nullability >> i & 1 == 1 { '!' } else { '?' }).collect();
            let mut sdl = "T".to_owned();
            for (i, wrapper) in wrappers.chars().rev().enumerate() {
                if i > 0 {
                    sdl = format!("[{sdl}]");
                }
                if wrapper == '!' {
                    sdl.push('!');
                }
            }
            all.push((sdl, wrappers));
        }
    }
    all
}

#[test]
fn wrappers_are_read_from_sdl() {
    let all = all_wrapped_types();
    assert_eq!(all.len(), 30);
    assert!(all.contains(&("[[T!]]!".to_owned(), "!?!".to_owned())));
    let fields: String = all.iter().enumerate().map(|(i, (sdl, _))| format!("f{i}: {sdl}\n")).collect();
    let schema = schema(&format!("type T {{ {fields} }} type Query {{ t: T }}"));
    for (i, (sdl, wrappers)) in all.iter().enumerate() {
        let ty = get(&schema, "T").field(&format!("f{i}")).unwrap().ty();
        assert_eq!(ty.unparse_wrappers(), *wrappers, "{sdl}");
        assert_eq!(*ty, TypeExpr::parse(wrappers, "T").unwrap(), "{sdl}");
        assert_eq!(*ty, schema.to_type_expr(wrappers, "T").unwrap(), "{sdl}");
        assert_eq!(ty.list_depth(), wrappers.len() - 1, "{sdl}");
        assert_eq!(ty.is_list(), wrappers.len() > 1, "{sdl}");
        assert_eq!(ty.is_nullable(), wrappers.starts_with('?'), "{sdl}");
        let expected = (wrappers.len() > 1).then(|| wrappers[1..].to_owned());
        assert_eq!(ty.unwrap_list().map(|it| it.unparse_wrappers()), expected, "{sdl}");
        assert_eq!(ty.unwrap_lists().unparse_wrappers(), wrappers[wrappers.len() - 1..], "{sdl}");
        for (depth, wrapper) in wrappers.chars().enumerate() {
            assert_eq!(ty.nullable_at_depth(depth).unwrap(), wrapper == '?', "{sdl} at {depth}");
        }
        assert!(ty.nullable_at_depth(wrappers.len()).is_err(), "{sdl}");
    }
}

#[test]
fn malformed_wrappers_are_rejected() {
    let schema = schema("type Query { a: Int }");
    for wrappers in ["", "x", "?x", " ?"] {
        assert!(TypeExpr::parse(wrappers, "Int").is_err(), "{wrappers}");
        assert!(schema.to_type_expr(wrappers, "Int").is_err(), "{wrappers}");
    }
    assert!(schema.to_type_expr("?", "Missing").is_err());
}
