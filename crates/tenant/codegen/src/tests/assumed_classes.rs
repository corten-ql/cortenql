// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/util/AssumedClasses.kt
use std::collections::{HashMap, HashSet};
use vd_shared_codegen::names::KmName;

// Kotlin line 5
pub fn assumed_classes_for_codegen() -> Inferred { set_of(KmName::new("com/airbnb/viaduct/schema/base/ValueBase".to_owned()), KmName::new("com/airbnb/viaduct/schema/base/BuilderBase".to_owned()), KmName::new("com/airbnb/viaduct/schema/base/ViaductGeneratedObject".to_owned()), KmName::new("com/airbnb/viaduct/schema/base/ViaductInputType".to_owned()), KmName::new("com/airbnb/viaduct/schema/base/ViaductOutputType".to_owned()), KmName::new("com/airbnb/viaduct/schema/root/IMutation".to_owned()), KmName::new("com/airbnb/viaduct/schema/root/IQuery".to_owned()), KmName::new("com/airbnb/viaduct/types/IHasId".to_owned()), KmName::new("com/airbnb/viaduct/types/pointers/NodeTypeWithoutData".to_owned())) }
