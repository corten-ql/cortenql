//! Parsing of selection sets and fragments, shared by build-time and runtime logic.
use std::collections::{HashSet, VecDeque};

use apollo_compiler::ast::{Definition, Document, FragmentDefinition, Selection};
use apollo_compiler::{name, Name, Node};
use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use crate::parsed_selections::{add_sources, type_name as to_type_name, FragmentDefinitions, ParsedSelections};

/// Fragment name used for entry point fragments in selections strings.
pub const ENTRY_POINT_FRAGMENT_NAME: Name = name!("Main");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionsForm {
    Shorthand,
    Fragments,
    Operation,
}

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

/// Whether the first thing after leading comments is `{` or an operation keyword.
fn starts_with_operation(mut text: &str) -> bool {
    text = text.trim_start();
    while text.starts_with('#') {
        let Some(end) = text.find('\n') else { return false };
        text = text[end..].trim_start();
    }
    text.starts_with('{')
        || ["query", "mutation", "subscription"].iter().any(|keyword| {
            text.strip_prefix(keyword)
                .is_some_and(|rest| !rest.starts_with(|c: char| c == '_' || c.is_ascii_alphanumeric()))
        })
}

/// Whether a selections string is a field set, such as `id name`, as opposed to having a full
/// fragment definition, such as `fragment Main on User { id name }`, at the start of some line.
pub fn is_shorthand_form(selections: &str) -> bool {
    let mut lines = selections.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.trim_start().strip_prefix("fragment") {
            if rest.starts_with(char::is_whitespace) || (rest.is_empty() && lines.peek().is_some()) {
                return false;
            }
        }
    }
    true
}

/// Converts `id name` to `fragment Main on User { id name }`.
pub fn wrap_shorthand_as_fragment(selections: &str, type_name: &str) -> String {
    let indent = " ".repeat(8);
    trim_indent(&format!(
        "\n{indent}fragment {ENTRY_POINT_FRAGMENT_NAME} on {type_name} {{\n{indent}    {selections}\n{indent}}}\n{indent}"
    ))
}

/// Kotlin: `String.trimIndent()`.
fn trim_indent(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let is_blank = |line: &str| line.trim().is_empty();
    let indent = |line: &&str| line.chars().take_while(|c| c.is_whitespace()).count();
    let common = lines.iter().filter(|line| !is_blank(line)).map(indent).min().unwrap_or(0);
    let kept = lines.iter().enumerate().filter(|(i, line)| !((*i == 0 || *i == lines.len() - 1) && is_blank(line)));
    kept.map(|(_, line)| line.chars().skip(common).collect::<String>()).collect::<Vec<_>>().join("\n")
}

/// Turns any selections string into a document of fragments with a `fragment Main on <type_name>`.
/// The variable definitions of an operation are dropped, since variables bind by value at execution time.
///
/// Fails if an operation document does not contain exactly one operation.
pub fn normalize_to_fragment_document(
    selections: &str,
    type_name: &str,
    parse: impl FnOnce(&str) -> Result<Document, Throwable>,
) -> Result<Document, Throwable> {
    match classify(selections) {
        SelectionsForm::Shorthand => parse(&wrap_shorthand_as_fragment(selections, type_name)),
        SelectionsForm::Fragments => parse(selections),
        SelectionsForm::Operation => operation_document_as_fragment_document(parse(selections)?, type_name),
    }
}

pub fn parse_operation_selections(
    type_name: &str,
    operation_text: &str,
    known_fragments: &FragmentDefinitions,
    parse: impl FnOnce(&str) -> Result<Document, Throwable>,
) -> Result<ParsedSelections, Throwable> {
    let normalized = normalize_to_fragment_document(operation_text, type_name, parse)?;
    ParsedSelections::from_document(type_name, &inline_reachable_fragments(normalized, known_fragments))
}

fn operation_document_as_fragment_document(mut document: Document, type_name: &str) -> Result<Document, Throwable> {
    let operations: Vec<_> = document.definitions.iter().filter_map(Definition::as_operation_definition).collect();
    let [operation] = operations[..] else {
        return Err(IllegalArgumentException(format!(
            "a @GraphQLOperation document must contain exactly one operation, found {}",
            operations.len()
        ))
        .into());
    };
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
) -> Result<&'a Node<FragmentDefinition>, Throwable> {
    let fragments: Vec<_> = fragments.into_iter().collect();
    let entry = match fragments[..] {
        [only] => Some(only),
        _ => fragments.into_iter().find(|fragment| fragment.name == ENTRY_POINT_FRAGMENT_NAME),
    };
    entry.ok_or_else(|| {
        IllegalArgumentException(format!(
            "selections must contain only 1 fragment or have 1 fragment definition named {ENTRY_POINT_FRAGMENT_NAME}"
        ))
        .into()
    })
}
