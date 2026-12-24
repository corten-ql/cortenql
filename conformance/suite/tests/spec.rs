//! Section 6.1 of `docs/test-system-design.md`: the engine answers like oracle A, the executor that follows the
//! GraphQL specification. The properties differ in what their generators prefer.
//!
//! The numbers are percentages of cases that have to exercise a feature. They are about half of what the default
//! seed gives, so that other seeds pass too, and a generator that loses a feature does not.
use cortenql_conformance::property::{check, describe, verdict};
use cortenql_conformance::{corpus, runtime};
use cortenql_conformance_model::gen::GenConfig;
use cortenql_conformance_model::reference;

/// Everything at once, on all schemas.
#[test]
fn everything() {
    check(
        "everything",
        GenConfig::default(),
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

/// Which fields are selected, and how they are merged.
#[test]
fn selections() {
    let config = GenConfig {
        schemas: vec![
            "merge_objects",
            "merge_unions",
            "merge_interfaces",
            "merge_unrelated_interfaces",
            "mixed",
            "complex",
            "star_wars",
        ],
        merge_weight: 0.4,
        inline_fragment_weight: 0.25,
        fragment_spread_weight: 0.25,
        typename_weight: 0.12,
        condition_weight: 0.25,
        ..GenConfig::default()
    };
    check(
        "selections",
        config,
        &[
            ("abstract_type", 19),
            ("merge.across_fragments", 33),
            ("merge.field", 36),
            ("merge.selections", 18),
            ("condition.on_abstract_type", 15),
            ("inline.applies", 31),
            ("inline.does_not_apply", 5),
            ("inline.untyped", 22),
            ("spread.applies", 33),
            ("spread.does_not_apply", 4),
            ("spread.repeated", 11),
            ("condition.both", 30),
            ("include.literal", 27),
            ("include.variable", 33),
            ("skip.literal", 29),
            ("skip.variable", 33),
        ],
    );
}

/// Arguments and variables, also those of which parts do not fit, or only fit because upstream is lenient.
#[test]
fn inputs() {
    let config = GenConfig {
        schemas: vec!["input", "complex", "one_of", "mixed", "star_wars"],
        random_schema_weight: 0.5,
        variable_weight: 0.5,
        explicit_null_value_weight: 0.15,
        wrong_variable_weight: 0.02,
        ..GenConfig::default()
    };
    check(
        "inputs",
        config,
        &[
            ("argument.absent_variable", 4),
            ("argument.default", 11),
            ("argument.list", 10),
            ("argument.nested_variable", 10),
            ("argument.null", 6),
            ("argument.object", 8),
            ("argument.variable", 24),
            ("variable.absent", 6),
            ("variable.default", 12),
            ("variable.null", 3),
            ("variable.custom_scalar", 5),
            ("variable.enum", 3),
            ("variable.input_object", 6),
            ("variable.one_of", 4),
            ("variable.rejected", 3),
            ("variable.scalar", 29),
            ("variable.single_for_list", 3),
        ],
    );
}

/// What resolvers give: failures, nulls and values that the type of the field does not allow. And when.
#[test]
fn results() {
    let config = GenConfig {
        schemas: vec!["null_bubbling", "mixed", "simple", "mutation", "star_wars"],
        random_schema_weight: 0.5,
        mutation_weight: 0.4,
        latency_weight: 0.4,
        null_non_nullable_weight: 0.1,
        resolver_exception_weight: 0.08,
        wrong_kind_weight: 0.2,
        ..GenConfig::default()
    };
    check(
        "results",
        config,
        &[
            ("failure", 11),
            ("list.nested", 12),
            ("null.allowed", 15),
            ("null.not_allowed", 2),
            ("propagation.from_field", 3),
            ("propagation.from_list_item", 1),
            ("propagation.further", 2),
            ("propagation.root", 4),
            ("result.converted", 5),
            ("result.custom_scalar", 8),
            ("result.does_not_fit", 4),
            ("result.impossible_type", 1),
            ("result.other_kind", 4),
            ("mutation.serial", 8),
            ("mutation.stops", 1),
            ("timing.later", 30),
        ],
    );
}

/// Subscriptions: whether they start, and the response to each event, which is like one to a query.
#[test]
fn subscriptions() {
    let config = GenConfig {
        subscription_weight: 1.0,
        mutation_weight: 0.0,
        undeclared_field_resolver_weight: 0.3,
        requirement_weight: 0.2,
        batching_weight: 0.2,
        node_weight: 0.3,
        checker_weight: 0.1,
        reference_weight: 0.2,
        selective_weight: 0.1,
        latency_weight: 0.4,
        ..GenConfig::default()
    };
    check(
        "subscriptions",
        config,
        &[
            ("checker.subscription", 1),
            ("node", 4),
            ("propagation.root", 1),
            ("subscription.ends_early", 2),
            ("subscription.refused", 3),
            ("subscription.several_events", 21),
            ("subscription.started", 38),
            ("timing.later", 25),
        ],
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
    if case.is_subscription() {
        println!("expected: {:#?}", reference::subscribe(&case));
        let observed =
            runtime::on_one_thread(async { runtime::Service::new(&case)?.subscribe(&case, usize::MAX).await });
        println!("observed: {observed:#?}");
        return verdict(&case).map(drop).unwrap_or_else(|problem| panic!("{problem}"));
    }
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
