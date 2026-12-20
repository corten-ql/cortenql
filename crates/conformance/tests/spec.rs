//! Section 6.1 of `docs/test-system-design.md`: the engine answers like oracle A, the executor that follows the
//! GraphQL specification. The properties differ in what their generators prefer.
//!
//! The numbers are percentages of cases that have to exercise a feature. They are about half of what the default
//! seed gives, so that other seeds pass too, and a generator that loses a feature does not.
use viaduct_conformance::property::{check, describe, verdict};
use viaduct_conformance::{corpus, runtime};
use viaduct_conformance_model::gen::GenConfig;
use viaduct_conformance_model::reference;

fn config() -> GenConfig {
    GenConfig::default()
}

/// Everything at once, on all schemas.
#[test]
fn everything() {
    check(
        "everything",
        config(),
        &[
            ("abstract_type", 12),
            ("alias", 36),
            ("argument.literal", 18),
            ("argument.variable", 13),
            ("condition.kept", 17),
            ("condition.left_out", 18),
            ("data", 12),
            ("failure", 5),
            ("list", 8),
            ("list.nested", 2),
            ("merge.selections", 11),
            ("mutation.serial", 3),
            ("null.allowed", 10),
            ("operation.by_name", 4),
            ("resolver", 45),
            ("spread.applies", 21),
            ("timing.later", 23),
            ("typename", 21),
            ("variable.default", 8),
        ],
    );
}

#[test]
fn field_merging() {
    let schemas = vec!["merge_objects", "merge_unions", "merge_interfaces", "merge_unrelated_interfaces", "mixed"];
    let config = GenConfig { schemas, merge_weight: 0.5, inline_fragment_weight: 0.2, ..config() };
    check(
        "field_merging",
        config,
        &[
            ("alias", 37),
            ("abstract_type", 23),
            ("merge.across_fragments", 32),
            ("merge.field", 39),
            ("merge.selections", 21),
            ("resolver", 41),
        ],
    );
}

#[test]
fn fragments_and_type_conditions() {
    let schemas =
        vec!["merge_unions", "merge_interfaces", "merge_unrelated_interfaces", "mixed", "complex", "star_wars"];
    let config = GenConfig {
        schemas,
        inline_fragment_weight: 0.25,
        fragment_spread_weight: 0.25,
        typename_weight: 0.15,
        ..config()
    };
    check(
        "fragments_and_type_conditions",
        config,
        &[
            ("abstract_type", 28),
            ("condition.on_abstract_type", 22),
            ("inline.applies", 34),
            ("inline.does_not_apply", 9),
            ("inline.untyped", 26),
            ("spread.applies", 35),
            ("spread.does_not_apply", 8),
            ("spread.repeated", 15),
            ("typename", 39),
        ],
    );
}

#[test]
fn skip_and_include() {
    let config =
        GenConfig { condition_weight: 0.4, inline_fragment_weight: 0.2, fragment_spread_weight: 0.2, ..config() };
    check(
        "skip_and_include",
        config,
        &[
            ("condition.both", 30),
            ("condition.kept", 33),
            ("condition.left_out", 38),
            ("include.literal", 27),
            ("include.variable", 33),
            ("skip.literal", 27),
            ("skip.variable", 33),
        ],
    );
}

#[test]
fn null_propagation() {
    let config = GenConfig {
        schemas: vec!["null_bubbling", "mixed", "simple", "star_wars"],
        null_non_nullable_weight: 0.15,
        resolver_exception_weight: 0.1,
        ..config()
    };
    check(
        "null_propagation",
        config,
        &[
            ("failure", 13),
            ("list.nested", 6),
            ("null.allowed", 17),
            ("null.not_allowed", 5),
            ("propagation.from_field", 5),
            ("propagation.from_list_item", 2),
            ("propagation.further", 3),
            ("propagation.root", 4),
        ],
    );
}

#[test]
fn arguments_and_variables() {
    let config = GenConfig {
        schemas: vec!["input", "complex", "one_of", "mixed", "star_wars"],
        variable_weight: 0.45,
        explicit_null_value_weight: 0.2,
        ..config()
    };
    check(
        "arguments_and_variables",
        config,
        &[
            ("argument.absent_variable", 6),
            ("argument.default", 15),
            ("argument.list", 10),
            ("argument.literal", 28),
            ("argument.nested_variable", 15),
            ("argument.null", 12),
            ("argument.object", 17),
            ("argument.variable", 32),
            ("variable.absent", 7),
            ("variable.default", 15),
            ("variable.null", 4),
        ],
    );
}

/// Variables of which parts do not fit, or only fit because upstream is lenient.
#[test]
fn variable_coercion() {
    let config = GenConfig { variable_weight: 0.6, wrong_variable_weight: 0.04, random_schema_weight: 0.8, ..config() };
    check(
        "variable_coercion",
        config,
        &[
            ("variable.custom_scalar", 7),
            ("variable.default", 10),
            ("variable.enum", 4),
            ("variable.input_object", 4),
            ("variable.null", 2),
            ("variable.one_of", 2),
            ("variable.rejected", 4),
            ("variable.scalar", 24),
            ("variable.single_for_list", 3),
        ],
    );
}

/// Values that the type of their field does not allow.
#[test]
fn result_coercion() {
    let config = GenConfig { wrong_kind_weight: 0.25, random_schema_weight: 0.8, ..config() };
    check(
        "result_coercion",
        config,
        &[
            ("result.converted", 5),
            ("result.custom_scalar", 13),
            ("result.does_not_fit", 5),
            ("result.impossible_type", 1),
            ("result.other_kind", 5),
        ],
    );
}

#[test]
fn mutations() {
    let schemas = vec!["simple", "mutation", "null_bubbling", "star_wars"];
    let config = GenConfig { schemas, mutation_weight: 0.9, latency_weight: 0.6, ..config() };
    check(
        "mutations",
        config,
        &[("failure", 7), ("mutation.serial", 30), ("propagation.root", 1), ("timing.later", 39)],
    );
}

/// Replays the corpus, or only the file in `CONFORMANCE_CASE`, and then shows all about it.
#[test]
fn replay() {
    let Ok(file) = std::env::var("CONFORMANCE_CASE") else {
        return corpus::replay().unwrap_or_else(|problems| panic!("{problems}"));
    };
    let case = corpus::load(&corpus::directory("corpus").join(file));
    println!("{}", describe(&case));
    let expected = reference::execute(&case);
    println!("expected data: {:?}", expected.data.as_ref().map(ToString::to_string));
    println!("expected errors: {:?}", expected.errors);
    expected.calls.iter().for_each(|call| println!("  {call:?}"));
    match runtime::run(&case) {
        Ok(observed) => {
            println!("observed data: {:?}", observed.data.as_ref().map(ToString::to_string));
            println!("observed errors: {:?}", observed.errors);
            observed.journal.iter().for_each(|event| println!("  {event:?}"));
        }
        Err(problem) => println!("{problem}"),
    }
    verdict(&case).unwrap_or_else(|problem| panic!("{problem}"));
}
