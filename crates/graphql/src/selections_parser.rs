//! Parsing of selection sets and fragments, shared by build-time and runtime logic.
//!
//! A resolver may write its required selections as a bare field set, as fragments or as an operation. This
//! module tells the forms apart ([`classify`]), rewrites each to a document of fragments with an entry
//! fragment named `Main` ([`normalize_to_fragment_document`]), and hands the result to `parsed_selections`
//! ([`parse_operation_selections`]). Parsing the text itself is left to the caller, which passes a function.
use std::collections::{HashSet, VecDeque};

use apollo_compiler::ast::{Definition, Document, FragmentDefinition, OperationDefinition, OperationType, Selection};
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{name, Name, Node};
use cortenql_errors::error::{Error, InvalidArgumentError};

use crate::parsed_selections::{add_sources, type_name as to_type_name, FragmentDefinitions, ParsedSelections};

/// Fragment name used for entry point fragments in selections strings.
pub const ENTRY_POINT_FRAGMENT_NAME: Name = name!("Main");

/// The three ways a selections string may be written. See [`classify`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionsForm {
    /// A bare field set, such as `id name`.
    Shorthand,
    /// One or more fragment definitions, such as `fragment Main on User { id name }`.
    Fragments,
    /// An operation document: the text starts with `{`, `query`, `mutation` or `subscription`.
    Operation,
}

/// The form of a selections string, decided from its text without parsing it.
///
/// Operations are detected first, since an operation document may itself contain fragments.
pub fn classify(selections: &str) -> SelectionsForm {
    if starts_with_operation(selections) {
        SelectionsForm::Operation
    } else if is_shorthand_form(selections) {
        SelectionsForm::Shorthand
    } else {
        SelectionsForm::Fragments
    }
}

/// Like [`classify`], for the selections that a resolver requires. `is_on_query` says whether they are on the query type.
///
/// They only read, so `mutation` and `subscription` are fields there, and `query` is one except on the query type.
pub fn classify_requirement(selections: &str, is_on_query: bool) -> SelectionsForm {
    let text = after_comments(selections);
    let is_operation = text.starts_with('{') || is_on_query && first_word(text).word == "query";
    match classify(selections) {
        SelectionsForm::Operation if !is_operation => SelectionsForm::Shorthand,
        form => form,
    }
}

/// Whether the first thing after leading comments is `{` or an operation keyword.
fn starts_with_operation(text: &str) -> bool {
    let text = after_comments(text);
    text.starts_with('{') || ["query", "mutation", "subscription"].contains(&first_word(text).word)
}

/// The text without the whitespace, commas and comments at its start.
fn after_comments(mut text: &str) -> &str {
    loop {
        text = text.trim_start_matches(|c: char| c.is_whitespace() || c == ',' || c == '\u{feff}');
        if !text.starts_with('#') {
            return text;
        }
        text = text.find('\n').map_or("", |end| &text[end..]);
    }
}

/// The start of a text.
struct FirstWord<'a> {
    /// The name that the text starts with. Empty if it starts with something else.
    word: &'a str,
    /// What follows the name.
    rest: &'a str,
}

fn first_word(text: &str) -> FirstWord<'_> {
    let end = text.find(|c: char| c != '_' && !c.is_ascii_alphanumeric()).unwrap_or(text.len());
    let (word, rest) = text.split_at(end);
    FirstWord { word, rest }
}

/// Whether a selections string is a field set, such as `id name`, as opposed to having a full
/// fragment definition, such as `fragment Main on User { id name }`, at the start of some line.
///
/// A field can be called `fragment` too, so the name and the `on` after it count as well.
pub fn is_shorthand_form(selections: &str) -> bool {
    let mut line_starts = std::iter::once(0).chain(selections.match_indices('\n').map(|(at, _)| at + 1));
    !line_starts.any(|start| {
        let keyword = first_word(selections[start..].trim_start());
        let name = first_word(after_comments(keyword.rest));
        let on = first_word(after_comments(name.rest));
        keyword.word == "fragment" && !name.word.is_empty() && on.word == "on"
    })
}

/// Converts `id name` to `fragment Main on User { id name }`.
pub fn wrap_shorthand_as_fragment(selections: &str, type_name: &str) -> String {
    let indent = " ".repeat(8);
    trim_indent(&format!(
        "\n{indent}fragment {ENTRY_POINT_FRAGMENT_NAME} on {type_name} {{\n{indent}    {selections}\n{indent}}}\n{indent}"
    ))
}

/// Removes the common leading whitespace of the non-blank lines, and a blank first and last line.
fn trim_indent(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let is_blank = |line: &str| line.trim().is_empty();
    let indent = |line: &&str| line.chars().take_while(|c| c.is_whitespace()).count();
    let common = lines.iter().filter(|line| !is_blank(line)).map(indent).min().unwrap_or(0);
    let kept = lines.iter().enumerate().filter(|(i, line)| !((*i == 0 || *i == lines.len() - 1) && is_blank(line)));
    kept.map(|(_, line)| line.chars().skip(common).collect::<String>()).collect::<Vec<_>>().join("\n")
}

/// Turns a selections string of this form into a document of fragments with a `fragment Main on <type_name>`.
/// The variable definitions of an operation are dropped, since variables bind by value at execution time.
///
/// Fails if an operation document does not contain exactly one operation.
pub fn normalize_to_fragment_document(
    selections: &str,
    form: SelectionsForm,
    type_name: &str,
    parse: impl FnOnce(&str) -> Result<Document, Error>,
) -> Result<Document, Error> {
    match form {
        SelectionsForm::Shorthand => parse(&wrap_shorthand_as_fragment(selections, type_name)),
        SelectionsForm::Fragments => parse(selections),
        SelectionsForm::Operation => operation_document_as_fragment_document(parse(selections)?, type_name),
    }
}

/// What a resolver runs with `ctx.query` or `ctx.mutation`. See [`parse_operation_selections`].
#[derive(Debug, Clone)]
pub struct OperationSelections {
    /// The selections of the operation on the root type.
    pub selections: ParsedSelections,
    /// A document with the operation and the fragments that it uses, which can be validated.
    pub document: Document,
    /// Whether the text was an operation, which can declare variables. The other forms cannot.
    pub is_operation: bool,
}
impl OperationSelections {
    /// The operation of the document.
    pub fn operation(&self) -> &Node<OperationDefinition> {
        let mut operations = self.document.definitions.iter().filter_map(Definition::as_operation_definition);
        operations.next().expect("the document was made with an operation")
    }
}

/// Parses an operation of the type `operation_type`, whose root type is `type_name`. It can have any of the three
/// forms.
///
/// `parse` turns text into a document. Fragments of `known_fragments` that the text spreads, directly or
/// through other fragments, are added to the result. Fails when `parse` fails, when an operation document
/// does not have exactly one operation, when a fragment spreads itself, or as [`ParsedSelections::from_document`]
/// does. Nothing is compared with a schema.
pub fn parse_operation_selections(
    type_name: &str,
    operation_type: OperationType,
    operation_text: &str,
    known_fragments: &FragmentDefinitions,
    parse: impl FnOnce(&str) -> Result<Document, Error>,
) -> Result<OperationSelections, Error> {
    let mut own_operation = None;
    let normalized = normalize_to_fragment_document(operation_text, classify(operation_text), type_name, |text| {
        let document = parse(text)?;
        own_operation = document.definitions.iter().find_map(Definition::as_operation_definition).cloned();
        Ok(document)
    })?;
    // Which fragment to start from is only about the text itself, and not about the fragments that are added.
    let own_selections = ParsedSelections::from_document(type_name, &normalized)?;
    let document = inline_reachable_fragments(normalized, known_fragments);
    // Nothing validates these selections, and what walks them later would never end.
    if let Some(circle) = find_circular_spreads(&document) {
        return Err(InvalidArgumentError(format!("A fragment cannot spread itself: {circle}")).into());
    }
    let selections = ParsedSelections { fragments: FragmentDefinitions::of_document(&document), ..own_selections };
    let is_operation = own_operation.is_some();
    let mut executable = document;
    let operation = match own_operation {
        // The first fragment was made from the operation.
        Some(operation) => {
            executable.definitions.remove(0);
            operation
        }
        None => Node::new(OperationDefinition {
            operation_type,
            name: None,
            variables: Default::default(),
            directives: Default::default(),
            selection_set: selections.selections.clone(),
        }),
    };
    if !is_operation {
        let entry = selections.entry_fragment().map(|fragment| fragment.name.clone());
        executable.definitions.retain(|definition| definition.name() != entry.as_ref());
    }
    executable.definitions.insert(0, Definition::OperationDefinition(operation));
    Ok(OperationSelections { selections, document: executable, is_operation })
}

/// The first fragments found that spread each other in a circle, as in `A -> B -> A`.
fn find_circular_spreads(document: &Document) -> Option<String> {
    let fragments = document.definitions.iter().filter_map(Definition::as_fragment_definition);
    let spreads: IndexMap<Name, Vec<Name>> = fragments
        .map(|fragment| {
            let mut names = Vec::new();
            for_each_spread(&fragment.selection_set, &mut |name| names.push(name.clone()));
            (fragment.name.clone(), names)
        })
        .collect();
    let mut done = HashSet::new();
    for start in spreads.keys() {
        // The fragments that lead to the current one, each with the spreads that are still to follow. Not a
        // recursive function, so that a long chain of fragments does not fill the stack.
        let mut path = vec![(start, spreads[start].iter())];
        while let Some((name, rest)) = path.last_mut() {
            let Some(next) = rest.next() else {
                done.insert(*name);
                path.pop();
                continue;
            };
            if let Some(first) = path.iter().position(|(name, _)| *name == next) {
                let circle = path[first..].iter().map(|(name, _)| name.as_str()).chain([next.as_str()]);
                return Some(circle.collect::<Vec<_>>().join(" -> "));
            }
            if let Some((next, below)) = spreads.get_key_value(next).filter(|_| !done.contains(next)) {
                path.push((next, below.iter()));
            }
        }
    }
    None
}

/// Replaces the single operation of `document` with a `fragment Main on <type_name>` that has its selections.
/// The fragment comes first, and everything that is not a fragment definition is dropped.
fn operation_document_as_fragment_document(mut document: Document, type_name: &str) -> Result<Document, Error> {
    let operations: Vec<_> = document.definitions.iter().filter_map(Definition::as_operation_definition).collect();
    let [operation] = operations[..] else {
        return Err(InvalidArgumentError(format!(
            "a @GraphQLOperation document must contain exactly one operation, found {}",
            operations.len()
        ))
        .into());
    };
    if document
        .definitions
        .iter()
        .any(|it| it.as_fragment_definition().is_some() && it.name() == Some(&ENTRY_POINT_FRAGMENT_NAME))
    {
        let message = "a fragment next to an operation cannot be called Main, which is the name of the operation's own selections";
        return Err(InvalidArgumentError(message.into()).into());
    }
    let entry = operation.same_location(FragmentDefinition {
        name: ENTRY_POINT_FRAGMENT_NAME,
        type_condition: to_type_name(type_name)?,
        directives: Default::default(),
        selection_set: operation.selection_set.clone(),
    });
    document.definitions.retain(|definition| matches!(definition, Definition::FragmentDefinition(_)));
    document.definitions.insert(0, Definition::FragmentDefinition(entry));
    Ok(document)
}

/// Appends the `known_fragments` that can be reached from the spreads in `document`, so every spread
/// resolves locally. A fragment defined in `document` hides a known one with the same name.
pub fn inline_reachable_fragments(mut document: Document, known_fragments: &FragmentDefinitions) -> Document {
    if known_fragments.is_empty() {
        return document;
    }
    let local: Vec<_> = document.definitions.iter().filter_map(Definition::as_fragment_definition).cloned().collect();
    let mut defined: HashSet<Name> = local.iter().map(|fragment| fragment.name.clone()).collect();
    let mut queue = VecDeque::from(local);
    let mut found_any = false;
    while let Some(fragment) = queue.pop_front() {
        for_each_spread(&fragment.selection_set, &mut |name| {
            if defined.contains(name) {
                return;
            }
            if let Some(known) = known_fragments.get(name) {
                defined.insert(name.clone());
                document.definitions.push(Definition::FragmentDefinition(known.clone()));
                queue.push_back(known.clone());
                found_any = true;
            }
        });
    }
    if found_any {
        add_sources(&mut document.sources, known_fragments.sources());
    }
    document
}

/// Calls `on_spread` with the name of every fragment spread in `selections`, at any depth.
fn for_each_spread(selections: &[Selection], on_spread: &mut impl FnMut(&Name)) {
    for selection in selections {
        match selection {
            Selection::FragmentSpread(spread) => on_spread(&spread.fragment_name),
            Selection::Field(field) => for_each_spread(&field.selection_set, on_spread),
            Selection::InlineFragment(fragment) => for_each_spread(&fragment.selection_set, on_spread),
        }
    }
}

/// The only fragment, or among several the one named [`ENTRY_POINT_FRAGMENT_NAME`].
pub fn find_entry_point_fragment<'a>(
    fragments: impl IntoIterator<Item = &'a Node<FragmentDefinition>>,
) -> Result<&'a Node<FragmentDefinition>, Error> {
    let fragments: Vec<_> = fragments.into_iter().collect();
    let entry = match fragments[..] {
        [only] => Some(only),
        _ => fragments.into_iter().find(|fragment| fragment.name == ENTRY_POINT_FRAGMENT_NAME),
    };
    entry.ok_or_else(|| {
        InvalidArgumentError(format!(
            "selections must contain only 1 fragment or have 1 fragment definition named {ENTRY_POINT_FRAGMENT_NAME}"
        ))
        .into()
    })
}
