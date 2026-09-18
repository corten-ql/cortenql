// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/instrumentation/resolver/ChainedResolverInstrumentationTest.kt
use std::collections::{HashMap, HashSet};
use crate::resolver_metadata::ResolverMetadata;
use vd_engine_runtime::chained_resolver_instrumentation::ChainedResolverInstrumentation;

// Kotlin line 15
pub struct ChainedResolverInstrumentationTest {

}

impl ChainedResolverInstrumentationTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn batch_dispatch_reaches_each_instrumentation_once_with_its_own_state(&self) {
        let metadata = ResolverMetadata::for_modern("BatchResolver".to_owned());
        let first_observations = vec![];
        let second_observations = vec![];
        let instrumentations = vec![first_observations, second_observations].todo!("translate CallExpression at Kotlin line 21");
        let chain = ChainedResolverInstrumentation::new(instrumentations);
        let state = chain.create_instrumentation_state(ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new());
        chain.on_batch_resolver_dispatch(metadata, 3, state);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 41")], first_observations);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 42")], second_observations);
    }

    pub fn batch_invocation_reaches_each_instrumentation_once_with_its_own_state(&self) {
        let metadata = ResolverMetadata::for_modern("BatchResolver".to_owned());
        let first_observations = vec![];
        let second_observations = vec![];
        let instrumentations = vec![first_observations, second_observations].todo!("translate CallExpression at Kotlin line 50");
        let chain = ChainedResolverInstrumentation::new(instrumentations);
        let state = chain.create_instrumentation_state(ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new());
        chain.on_batch_resolver_invocation(metadata, 3, state);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 70")], first_observations);
        assert_eq!(vec![todo!("translate BinaryExpression at Kotlin line 71")], second_observations);
    }

    pub fn create_instrumentation_state_creates_state_for_all_instrumentations(&self) {
        let state1 = todo!("translate ObjectLiteralExpression at Kotlin line 76");
        let state2 = todo!("translate ObjectLiteralExpression at Kotlin line 77");
        let instr1_create_state_called = AtomicBoolean::new(false);
        let instr2_create_state_called = AtomicBoolean::new(false);
        let instr1 = todo!("translate ObjectLiteralExpression at Kotlin line 81");
        let instr2 = todo!("translate ObjectLiteralExpression at Kotlin line 88");
        let chained = ChainedResolverInstrumentation::new(vec![instr1, instr2]);
        let state = chained.create_instrumentation_state(ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new());
        assert(todo!("translate IsExpression at Kotlin line 97"));
        let chained_state = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 98");
        assert_eq!(state1, chained_state.get_state(instr1));
        assert_eq!(state2, chained_state.get_state(instr2));
        assert!(instr1_create_state_called.get());
        assert!(instr2_create_state_called.get());
    }

    pub fn instrument_resolver_execution_chains_all_instrumentations(&self) { todo!("translate CallExpression at Kotlin line 108") }

    pub fn begin_fetch_selection_begins_all_instrumentations_and_finishes_in_reverse_order(&self) {
        let parameters = ViaductResolverInstrumentation::InstrumentFetchSelectionParameters::new("testSelection".to_owned());
        let events = vec![];
        let instr1 = todo!("translate ObjectLiteralExpression at Kotlin line 156");
        let instr2 = todo!("translate ObjectLiteralExpression at Kotlin line 166");
        let chained = ChainedResolverInstrumentation::new(vec![instr1, instr2]);
        let state = chained.create_instrumentation_state(ViaductResolverInstrumentation::CreateInstrumentationStateParameters::new());
        chained.begin_fetch_selection(parameters, state).finish(None);
        assert_eq!(vec!["begin1".to_owned(), "begin2".to_owned(), "finish2".to_owned(), "finish1".to_owned()], events);
    }
}
