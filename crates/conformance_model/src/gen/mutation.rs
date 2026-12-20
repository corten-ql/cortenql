//! Small changes to a valid document that make most documents invalid.
//!
//! A mutation does not look at the schema much, so some results are still valid. That is intended: two judges of a
//! document have to agree on these too.
use apollo_compiler::ast::{
    Argument, Definition, Directive, DirectiveList, Document, Field, FragmentDefinition, FragmentSpread,
    InlineFragment, OperationDefinition, Selection, Type, Value, VariableDefinition,
};
use apollo_compiler::{Name, Node};

use super::Draw;
use crate::case::SchemaSpec;

type Mutation = fn(&mut Document, &SchemaSpec, &mut Draw) -> Option<()>;

/// All mutations, by the mistake that they usually make.
const MUTATIONS: &[(&str, Mutation)] = &[
    ("nothing", |_, _, _| Some(())),
    ("unknown field", unknown_field),
    ("wrong argument", wrong_argument),
    ("missing argument", missing_argument),
    ("unknown argument", unknown_argument),
    ("unused variable", unused_variable),
    ("undefined variable", undefined_variable),
    ("unused fragment", unused_fragment),
    ("undefined fragment", undefined_fragment),
    ("fragment cycle", fragment_cycle),
    ("conflicting fields", conflicting_fields),
    ("variable position", variable_position),
    ("variable default", variable_default),
    ("directive", directive),
    ("duplicate name", duplicate_name),
    ("selection on a leaf", selection_on_leaf),
    ("missing selection", missing_selection),
    ("type condition", type_condition),
    ("operation name", operation_name),
];
/// The names of all mutations.
pub fn names() -> impl Iterator<Item = &'static str> {
    MUTATIONS.iter().map(|(name, _)| *name)
}

/// Applies one mutation to the document and gives its name. Another one is tried if the document has no place for it.
pub fn mutate(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> &'static str {
    loop {
        let (name, mutation) = draw.pick(MUTATIONS);
        if mutation(document, schema, draw).is_some() {
            return name;
        }
    }
}

// ------------------------------------------------------------------------------------------- places

fn name(text: &str) -> Name {
    Name::new(text).expect("it is a name")
}
fn chosen<'a, T>(all: &'a mut [T], draw: &mut Draw) -> Option<&'a mut T> {
    if all.is_empty() {
        return None;
    }
    let index = draw.below(all.len());
    all.get_mut(index)
}
fn operations(document: &mut Document) -> Vec<&mut OperationDefinition> {
    let definitions = document.definitions.iter_mut();
    let operations = definitions.filter_map(|definition| match definition {
        Definition::OperationDefinition(operation) => Some(operation.make_mut()),
        _ => None,
    });
    operations.collect()
}
fn fragments(document: &mut Document) -> Vec<&mut FragmentDefinition> {
    let definitions = document.definitions.iter_mut();
    let fragments = definitions.filter_map(|definition| match definition {
        Definition::FragmentDefinition(fragment) => Some(fragment.make_mut()),
        _ => None,
    });
    fragments.collect()
}
/// Calls the function for every selection set. An address instead of a borrow could not be given to a caller, since
/// the sets contain each other.
fn each_set(document: &mut Document, visit: &mut dyn FnMut(&mut Vec<Selection>)) {
    fn walk(set: &mut Vec<Selection>, visit: &mut dyn FnMut(&mut Vec<Selection>)) {
        visit(set);
        for selection in set {
            match selection {
                Selection::Field(field) if field.selection_set.is_empty() => {}
                Selection::Field(field) => walk(&mut field.make_mut().selection_set, visit),
                Selection::InlineFragment(inline) => walk(&mut inline.make_mut().selection_set, visit),
                Selection::FragmentSpread(_) => {}
            }
        }
    }
    for definition in &mut document.definitions {
        match definition {
            Definition::OperationDefinition(operation) => walk(&mut operation.make_mut().selection_set, visit),
            Definition::FragmentDefinition(fragment) => walk(&mut fragment.make_mut().selection_set, visit),
            _ => {}
        }
    }
}
/// Changes one of the selection sets that the function `fits`.
fn change_set(
    document: &mut Document,
    draw: &mut Draw,
    fits: impl Fn(&[Selection]) -> bool,
    change: impl FnOnce(&mut Vec<Selection>, &mut Draw),
) -> Option<()> {
    let mut count = 0;
    each_set(document, &mut |set| count += usize::from(fits(set)));
    let mut left = (count > 0).then(|| draw.below(count))?;
    let mut change = Some(change);
    each_set(document, &mut |set| {
        if fits(set) {
            match (left, change.take()) {
                (0, Some(change)) => change(set, draw),
                (_, waiting) => change = waiting,
            }
            left = left.wrapping_sub(1);
        }
    });
    Some(())
}
/// Changes one of the fields that the function `fits`.
fn change_field(
    document: &mut Document,
    draw: &mut Draw,
    fits: impl Fn(&Field) -> bool,
    change: impl FnOnce(&mut Field, &mut Draw),
) -> Option<()> {
    let is_it = |selection: &Selection| selection.as_field().is_some_and(|field| fits(field));
    change_set(
        document,
        draw,
        |set| set.iter().any(is_it),
        |set, draw| {
            let mut fitting: Vec<_> = set.iter_mut().filter(|selection| is_it(selection)).collect();
            if let Some(Selection::Field(field)) = chosen(&mut fitting, draw) {
                change(field.make_mut(), draw);
            }
        },
    )
}
fn new_field(field: &str) -> Field {
    Field {
        alias: None,
        name: name(field),
        arguments: Vec::new(),
        directives: DirectiveList::new(),
        selection_set: Vec::new(),
    }
}
fn insert(set: &mut Vec<Selection>, selection: Selection, draw: &mut Draw) {
    set.insert(draw.below(set.len() + 1), selection);
}
fn value(draw: &mut Draw) -> Value {
    let item = |text: &str| Node::new(Value::String(text.to_owned()));
    let values = [
        Value::Null,
        Value::Int(1.into()),
        Value::Float(1.5.into()),
        Value::String("a".into()),
        Value::Boolean(true),
        Value::Enum(name("A")),
        Value::List(Vec::new()),
        Value::List(vec![item("a"), Node::new(Value::Null)]),
        Value::Object(Vec::new()),
        Value::Object(vec![(name("a"), item("b")), (name("b"), item("b"))]),
        Value::Variable(name("v0")),
    ];
    draw.pick(&values).clone()
}
/// Changes the value or something in it. What is added to a list or an object comes after parts that are right.
fn spoil(old: &mut Value, draw: &mut Draw) {
    match old {
        Value::List(items) if draw.chance(0.7) => match chosen(items, draw) {
            Some(item) if draw.chance(0.5) => spoil(item.make_mut(), draw),
            _ => items.push(value(draw).into()),
        },
        Value::Object(fields) if draw.chance(0.7) => match chosen(fields, draw) {
            Some((_, field)) if draw.chance(0.7) => spoil(field.make_mut(), draw),
            _ => fields.push((name(draw.pick(&["a", "b", "nope"])), value(draw).into())),
        },
        old => *old = value(draw),
    }
}
/// Some type of the schema, or one that it does not have.
fn type_name(schema: &SchemaSpec, draw: &mut Draw) -> Name {
    let types = schema.types.iter().map(|ty| ty.name.as_str());
    name(draw.pick(&types.chain(["Int", "Boolean", "String", "Nope"]).collect::<Vec<_>>()))
}

// ---------------------------------------------------------------------------------------- mutations

fn unknown_field(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let all = schema.types.iter().flat_map(|ty| schema.fields(&ty.name)).map(|field| field.name.as_str());
    let field = new_field(draw.pick(&all.chain(["nope", "__schema", "__nope"]).collect::<Vec<_>>()));
    change_set(document, draw, |_| true, |set, draw| insert(set, Selection::Field(field.into()), draw))
}
fn wrong_argument(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let change = |field: &mut Field, draw: &mut Draw| {
        if let Some(argument) = chosen(&mut field.arguments, draw) {
            spoil(argument.make_mut().value.make_mut(), draw);
        }
    };
    change_field(document, draw, |field| !field.arguments.is_empty(), change)
}
fn missing_argument(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let change = |field: &mut Field, draw: &mut Draw| {
        field.arguments.remove(draw.below(field.arguments.len()));
    };
    change_field(document, draw, |field| !field.arguments.is_empty(), change)
}
fn unknown_argument(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let change = |field: &mut Field, draw: &mut Draw| {
        let argument = Argument { name: name(draw.pick(&["nope", "a0", "more"])), value: value(draw).into() };
        field.arguments.push(argument.into());
    };
    change_field(document, draw, |_| true, change)
}
fn definition(variable: &str, ty: Type) -> Node<VariableDefinition> {
    let directives = DirectiveList::new();
    VariableDefinition { name: name(variable), ty: ty.into(), default_value: None, directives }.into()
}
fn unused_variable(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let ty = Type::Named(type_name(schema, draw));
    chosen(&mut operations(document), draw)?.variables.push(definition("unused", ty));
    Some(())
}
fn undefined_variable(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let mut operations = operations(document);
    operations.retain(|operation| !operation.variables.is_empty());
    let variables = &mut chosen(&mut operations, draw)?.variables;
    variables.remove(draw.below(variables.len()));
    Some(())
}
fn unused_fragment(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let fragment = FragmentDefinition {
        name: name("Unused"),
        type_condition: type_name(schema, draw),
        directives: DirectiveList::new(),
        selection_set: vec![Selection::Field(new_field("__typename").into())],
    };
    let index = draw.below(document.definitions.len() + 1);
    document.definitions.insert(index, Definition::FragmentDefinition(fragment.into()));
    Some(())
}
fn spread(fragment: &str) -> FragmentSpread {
    FragmentSpread { fragment_name: name(fragment), directives: DirectiveList::new() }
}
fn undefined_fragment(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let is_fragment = |definition: &Definition| definition.as_fragment_definition().is_some();
    let places: Vec<_> = (0..document.definitions.len()).filter(|i| is_fragment(&document.definitions[*i])).collect();
    if !places.is_empty() && draw.chance(0.5) {
        document.definitions.remove(*draw.pick(&places));
        return Some(());
    }
    change_set(
        document,
        draw,
        |_| true,
        |set, draw| insert(set, Selection::FragmentSpread(spread("Nope").into()), draw),
    )
}
/// A spread of some fragment somewhere in some fragment.
fn fragment_cycle(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let names: Vec<_> = fragments(document).iter().map(|fragment| fragment.name.clone()).collect();
    let spread = spread((!names.is_empty()).then(|| draw.pick(&names))?);
    let mut fragments = fragments(document);
    insert(&mut chosen(&mut fragments, draw)?.selection_set, Selection::FragmentSpread(spread.into()), draw);
    Some(())
}
/// A field with the key of another one, or with other arguments.
fn conflicting_fields(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let fields =
        |set: &[Selection]| set.iter().filter_map(|selection| selection.as_field().cloned()).collect::<Vec<_>>();
    let change = |set: &mut Vec<Selection>, draw: &mut Draw| {
        let all = fields(set);
        let mut copy = (**draw.pick(&all)).clone();
        if draw.chance(0.3) && !copy.arguments.is_empty() {
            copy.arguments[0].make_mut().value = value(draw).into();
        } else {
            copy.alias = Some(draw.pick(&all).response_name().clone());
        }
        // Another selection set can hide the conflict from a check that is too simple.
        if draw.chance(0.5) {
            let selection_set = vec![Selection::Field(copy.into())];
            let inline = InlineFragment { type_condition: None, directives: DirectiveList::new(), selection_set };
            insert(set, Selection::InlineFragment(inline.into()), draw);
        } else {
            insert(set, Selection::Field(copy.into()), draw);
        }
    };
    change_set(document, draw, |set| !fields(set).is_empty(), change)
}
fn change_variable(
    document: &mut Document,
    draw: &mut Draw,
    change: impl FnOnce(&mut VariableDefinition, &mut Draw),
) -> Option<()> {
    let mut operations = operations(document);
    let mut variables: Vec<_> = operations.iter_mut().flat_map(|operation| operation.variables.iter_mut()).collect();
    change(chosen(&mut variables, draw)?.make_mut(), draw);
    Some(())
}
/// Allows or excludes null, for the type or for items at some depth.
fn change_nullability(ty: Type, draw: &mut Draw) -> Type {
    match ty {
        Type::List(item) if draw.chance(0.6) => Type::List(Box::new(change_nullability(*item, draw))),
        Type::NonNullList(item) if draw.chance(0.6) => Type::NonNullList(Box::new(change_nullability(*item, draw))),
        ty if ty.is_non_null() => ty.nullable(),
        ty => ty.non_null(),
    }
}
fn variable_position(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    change_variable(document, draw, |variable, draw| {
        let ty = (*variable.ty).clone();
        let ty = match draw.below(5) {
            0 => Type::Named(type_name(schema, draw)),
            1 => ty.list(),
            2 => ty.item_type().clone(),
            _ => change_nullability(ty, draw),
        };
        variable.ty = ty.into();
    })
}
fn variable_default(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    change_variable(document, draw, |variable, draw| {
        variable.default_value = match variable.default_value.take() {
            Some(mut old) if draw.chance(0.5) => {
                spoil(old.make_mut(), draw);
                Some(old)
            }
            _ => draw.chance(0.7).then(|| value(draw).into()),
        };
    })
}
/// A directive that is unknown, in a wrong place, there twice, or without its argument.
fn directive(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let mut new = Directive {
        name: name(draw.pick(&["skip", "include", "deprecated", "oneOf", "specifiedBy", "nope"])),
        arguments: Vec::new(),
    };
    if draw.chance(0.7) {
        let value = if draw.chance(0.7) { Value::Boolean(true) } else { value(draw) };
        new.arguments.push(Argument { name: name("if"), value: value.into() }.into());
    }
    if draw.chance(0.5) {
        return change_set(
            document,
            draw,
            |set| !set.is_empty(),
            |set, draw| {
                let directives = match chosen(set, draw) {
                    Some(Selection::Field(field)) => &mut field.make_mut().directives,
                    Some(Selection::FragmentSpread(spread)) => &mut spread.make_mut().directives,
                    Some(Selection::InlineFragment(inline)) => &mut inline.make_mut().directives,
                    None => return,
                };
                directives.push(new);
            },
        );
    }
    let directives = match chosen(&mut document.definitions, draw)? {
        Definition::OperationDefinition(operation) => {
            let operation = operation.make_mut();
            match chosen(&mut operation.variables, draw) {
                Some(variable) if draw.chance(0.5) => &mut variable.make_mut().directives,
                _ => &mut operation.directives,
            }
        }
        Definition::FragmentDefinition(fragment) => &mut fragment.make_mut().directives,
        _ => return None,
    };
    directives.push(new);
    Some(())
}
fn duplicate_name(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    match draw.below(3) {
        0 => {
            let again = draw.pick(&document.definitions).clone();
            document.definitions.push(again);
            Some(())
        }
        1 => {
            let mut operations = operations(document);
            operations.retain(|operation| !operation.variables.is_empty());
            let variables = &mut chosen(&mut operations, draw)?.variables;
            let again = draw.pick(variables).clone();
            variables.push(again);
            Some(())
        }
        _ => {
            let change = |field: &mut Field, draw: &mut Draw| {
                let again = draw.pick(&field.arguments).clone();
                field.arguments.push(again);
            };
            change_field(document, draw, |field| !field.arguments.is_empty(), change)
        }
    }
}
fn selection_on_leaf(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let change =
        |field: &mut Field, _: &mut Draw| field.selection_set.push(Selection::Field(new_field("__typename").into()));
    change_field(document, draw, |field| field.selection_set.is_empty(), change)
}
fn missing_selection(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let change = |field: &mut Field, _: &mut Draw| field.selection_set.clear();
    change_field(document, draw, |field| !field.selection_set.is_empty(), change)
}
fn type_condition(document: &mut Document, schema: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    let on = type_name(schema, draw);
    if draw.chance(0.4) {
        chosen(&mut fragments(document), draw)?.type_condition = on;
        return Some(());
    }
    let selection_set = vec![Selection::Field(new_field("__typename").into())];
    let inline = InlineFragment { type_condition: Some(on), directives: DirectiveList::new(), selection_set };
    change_set(document, draw, |_| true, |set, draw| insert(set, Selection::InlineFragment(inline.into()), draw))
}
/// A document with several operations needs a name for each.
fn operation_name(document: &mut Document, _: &SchemaSpec, draw: &mut Draw) -> Option<()> {
    if draw.chance(0.5) {
        chosen(&mut operations(document), draw)?.name = None;
        return Some(());
    }
    let mut operation = (*operations(document).first()?).clone();
    operation.name = draw.chance(0.7).then(|| name("Other"));
    document.definitions.push(Definition::OperationDefinition(operation.into()));
    Some(())
}
