// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/select/SelectionSetFactoryImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::selections::Selections;
use vd_tenant_api::selection_set_factory::SelectionSetFactory;
use vd_tenant_api::type_::Type;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_service_api::global_id_codec::GlobalIDCodec;

// Kotlin line 12
pub struct SelectionSetFactoryImpl {
    engine_selection_set_factory: Factory,
    global_id_codec: GlobalIDCodec,
}

impl SelectionSetFactoryImpl {
    pub fn new(engine_selection_set_factory: Factory, global_id_codec: GlobalIDCodec) -> Self {
        Self { engine_selection_set_factory, global_id_codec }
    }

    pub fn selections_on<T>(&self, type_: Type<T>, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T> { SelectionSetImpl::new(type_, self.engine_selection_set_factory.engine_selection_set(type_.name, selections, normalize_variables_for_engine(variables, self.global_id_codec))) }
}
