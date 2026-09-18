// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/instrumentation/TaggedMetricInstrumentation.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::i_viaduct_instrumentation::IViaductInstrumentation;
use vd_engine_api::i_viaduct_instrumentation::ViaductInstrumentationBase;
use vd_shared_utils::logger_property::logger;

// Kotlin line 21
pub struct TaggedMetricInstrumentation {
    pub meter_registry: MeterRegistry,
}

impl TaggedMetricInstrumentation {
    pub fn new(meter_registry: MeterRegistry) -> Self {
        Self { meter_registry }
    }

    pub fn begin_execution(&self, parameters: InstrumentationExecutionParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> {
        let timer_sample = Timer::start(self.meter_registry);
        let timer = Timer::builder(VIADUCT_EXECUTION_METER_NAME);
        todo!("translate SafeQualifiedExpression at Kotlin line 67");
        return SimpleInstrumentationContext::todo!("translate CallExpression at Kotlin line 71");
    }

    pub fn begin_execute_operation(&self, parameters: InstrumentationExecuteOperationParameters, state: Option<InstrumentationState>) -> Option<InstrumentationContext<ExecutionResult>> {
        let timer_sample = Timer::start(self.meter_registry);
        let timer = Timer::builder(VIADUCT_OPERATION_METER_NAME);
        todo!("translate SafeQualifiedExpression at Kotlin line 88");
        return SimpleInstrumentationContext::todo!("translate CallExpression at Kotlin line 92");
    }

    pub fn begin_field_fetching(&self, parameters: InstrumentationFieldFetchParameters, state: Option<InstrumentationState>) -> Option<FieldFetchingInstrumentationContext> {
        let timer_sample = Timer::start(self.meter_registry);
        let timer = Timer::builder(VIADUCT_FIELD_METER_NAME);
        todo!("translate SafeQualifiedExpression at Kotlin line 108");
        let parent_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 112");
        if parent_type != None {
            timer.tag("field".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 114"));
        } else {
            timer.tag("field".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 116"));
        };
        return todo!("translate ObjectLiteralExpression at Kotlin line 119");
    }
}

pub struct TaggedMetricInstrumentation_Companion {
    pub viaduct_execution_meter_name: String,
    pub viaduct_operation_meter_name: String,
    pub viaduct_field_meter_name: String,
    pub log: Inferred,
}

impl TaggedMetricInstrumentation_Companion {
    pub fn new() -> Self {
        Self { viaduct_execution_meter_name: "viaduct.execution".to_owned(), viaduct_operation_meter_name: "viaduct.operation".to_owned(), viaduct_field_meter_name: "viaduct.field".to_owned(), log: todo!("derive property at Kotlin line 33") }
    }
}
