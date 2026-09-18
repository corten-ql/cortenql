// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/configs.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::CompoundingWeightValidator;
use crate::config::ConfigKey;
use crate::config::IntRangeValidator;
use crate::config::IntValidator;
use crate::config::Unvalidated;
use crate::config::WeightValidator;
use vd_shared_mapping::ir::IR;

// Kotlin line 13
pub struct SchemaSize {

}

impl SchemaSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 20
pub struct TypeTypeWeights {
    pub zero: HashMap<TypeType, f64>,
}

impl TypeTypeWeights {
    pub fn new() -> Self {
        Self { zero: TypeType::values()::todo!("translate CallExpression at Kotlin line 26") }
    }
}

// Kotlin line 29
pub trait ObjectImplementsInterface {

}

// Kotlin line 32
pub trait InterfaceImplementsInterface {

}

// Kotlin line 38
pub trait MaxInterfaceNestingDepth {

}

// Kotlin line 49
pub trait FieldArgumentWeight {

}

// Kotlin line 60
pub struct DefaultValueWeight {

}

impl DefaultValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 66
pub struct IncludeBuiltinScalars {

}

impl IncludeBuiltinScalars {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 69
pub struct GenCustomScalars {

}

impl GenCustomScalars {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 72
pub struct IncludeBuiltinDirectives {

}

impl IncludeBuiltinDirectives {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 75
pub struct DirectiveIsRepeatable {

}

impl DirectiveIsRepeatable {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 78
pub struct DirectiveHasArgs {

}

impl DirectiveHasArgs {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 84
pub struct AppliedDirectiveWeight {

}

impl AppliedDirectiveWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 90
pub struct IncludeTypes {

}

impl IncludeTypes {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 96
pub struct TypeNameLength {

}

impl TypeNameLength {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 102
pub struct FieldNameLength {

}

impl FieldNameLength {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 109
pub struct DescriptionLength {

}

impl DescriptionLength {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 116
pub struct ListTypeWeight {

}

impl ListTypeWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 119
pub struct NonNullableTypeWeight {

}

impl NonNullableTypeWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 122
pub struct InputObjectTypeSize {

}

impl InputObjectTypeSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 125
pub struct OneOfTypeWeight {

}

impl OneOfTypeWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 128
pub trait InterfaceTypeSize {

}

// Kotlin line 134
pub struct ObjectTypeSize {

}

impl ObjectTypeSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 140
pub struct UnionTypeSize {

}

impl UnionTypeSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 143
pub struct EnumTypeSize {

}

impl EnumTypeSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 146
pub struct ImplicitNullValueWeight {

}

impl ImplicitNullValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 156
pub struct TypenameValueWeight {

}

impl TypenameValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 165
pub struct ExplicitNullValueWeight {

}

impl ExplicitNullValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 173
pub struct ListValueSize {

}

impl ListValueSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 176
pub struct SchemaUncoercedValueWeight {

}

impl SchemaUncoercedValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 186
pub struct DocumentUncoercedValueWeight {

}

impl DocumentUncoercedValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 196
pub struct MaxValueDepth {

}

impl MaxValueDepth {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 203
pub struct StringValueSize {

}

impl StringValueSize {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 206
pub struct SelectedTypeBias {

}

impl SelectedTypeBias {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 213
pub struct ScalarValueOverrides {

}

impl ScalarValueOverrides {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 219
pub trait GenInterfaceStubsIfNeeded {

}

// Kotlin line 228
pub struct BanFieldNames {

}

impl BanFieldNames {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 238
pub struct BanDirectiveNames {

}

impl BanDirectiveNames {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 241
pub struct FieldSelectionWeight {

}

impl FieldSelectionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 244
pub struct InlineFragmentWeight {

}

impl InlineFragmentWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 247
pub struct FragmentSpreadWeight {

}

impl FragmentSpreadWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 250
pub struct FragmentDefinitionWeight {

}

impl FragmentDefinitionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 253
pub struct UntypedInlineFragmentWeight {

}

impl UntypedInlineFragmentWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 256
pub struct MaxSelectionSetDepth {

}

impl MaxSelectionSetDepth {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 262
pub struct AliasWeight {

}

impl AliasWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 265
pub struct OperationCount {

}

impl OperationCount {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 268
pub struct AnonymousOperationWeight {

}

impl AnonymousOperationWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 274
pub struct VariableWeight {

}

impl VariableWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 280
pub struct NullNonNullableWeight {

}

impl NullNonNullableWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 283
pub struct ResolverExceptionWeight {

}

impl ResolverExceptionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 289
pub struct OutputObjectValueWeight {

}

impl OutputObjectValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 301
pub struct InputObjectValueWeight {

}

impl InputObjectValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 313
pub struct IntrospectionObjectValueWeight {

}

impl IntrospectionObjectValueWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 316
pub struct IncludeRequiredResolvers {

}

impl IncludeRequiredResolvers {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 339
pub struct UndeclaredFieldResolverWeight {

}

impl UndeclaredFieldResolverWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 347
pub struct UndeclaredNodeResolverWeight {

}

impl UndeclaredNodeResolverWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 355
pub struct UndeclaredNamespaceTypeWeight {

}

impl UndeclaredNamespaceTypeWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 361
pub struct DeterministicResolveWeight {

}

impl DeterministicResolveWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 370
pub struct NodeResolverFactory {

}

impl NodeResolverFactory {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 378
pub struct NodeResolverExceptionWeight {

}

impl NodeResolverExceptionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 385
pub struct FieldResolverFactory {

}

impl FieldResolverFactory {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 393
pub struct FieldResolverExceptionWeight {

}

impl FieldResolverExceptionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 400
pub struct VariablesResolverFactory {

}

impl VariablesResolverFactory {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 408
pub struct VariablesResolverExceptionWeight {

}

impl VariablesResolverExceptionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 415
pub struct SelectiveResolverWeight {

}

impl SelectiveResolverWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 423
pub struct BatchingResolverWeight {

}

impl BatchingResolverWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 430
pub struct ResolverFieldRefWeight {

}

impl ResolverFieldRefWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 435
pub struct RequiredSelectionSetWeight {

}

impl RequiredSelectionSetWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 447
pub struct ExerciseRequiredSelectionsWeight {

}

impl ExerciseRequiredSelectionsWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 455
pub struct BanSelectionCoordinates {

}

impl BanSelectionCoordinates {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 458
pub struct ResolverLatencyMillis {

}

impl ResolverLatencyMillis {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 466
pub struct CheckerExecutorFactory {

}

impl CheckerExecutorFactory {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 474
pub struct FieldCheckerWeight {

}

impl FieldCheckerWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 477
pub struct TypeCheckerWeight {

}

impl TypeCheckerWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 480
pub struct CheckerExceptionWeight {

}

impl CheckerExceptionWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 488
pub struct CheckerErrorWeight {

}

impl CheckerErrorWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 496
pub struct IDValueGenFactory {

}

impl IDValueGenFactory {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 499
pub struct DedupeCaseInsensitiveNames {

}

impl DedupeCaseInsensitiveNames {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 509
pub trait IdOfFieldWeight {

}

// Kotlin line 522
pub trait ConnectionCount {

}

// Kotlin line 532
pub struct DeclaredFieldResolverWeight {

}

impl DeclaredFieldResolverWeight {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 543
pub trait DeclaredNodeResolverWeight {

}
