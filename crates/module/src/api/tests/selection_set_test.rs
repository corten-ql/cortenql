use cortenql_engine::runtime::select::create_selections_from_text;

use super::starwars::Human;
use super::*;
use crate::api::selection_set::SelectionSet;

/// A small query can have selections that double at each level, also without aliases.
#[test]
fn structures_have_a_largest_size() {
    let sdl = "type Human implements A & B { next: Human name: String }
        interface A { next: Human } interface B { next: Human } extend type Query { human: Human }";
    let schema = context_for(sdl).schema().clone();
    let structure = |levels: usize| {
        let text = |level| match level < levels {
            true => format!("... on A {{ next {{ ...F{0} }} }} ... on B {{ next {{ ...F{0} }} }}", level + 1),
            false => "name".to_owned(),
        };
        let mut document = format!("fragment Main on Human {{ {} }}", text(0));
        for level in 1..=levels {
            document += &format!(" fragment F{level} on Human {{ {} }}", text(level));
        }
        SelectionSet::<Human>::of(vec![
            create_selections_from_text(&schema, "Human", &document, JsonMap::new()).unwrap()
        ])
        .structure()
    };
    assert_eq!(1, structure(5).unwrap().len());
    assert_error("The structure of the selections has more than 10000 parts", structure(40));
}
