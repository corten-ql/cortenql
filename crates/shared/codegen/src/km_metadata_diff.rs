// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/ctdiff/KmMetadataDiff.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 47
pub struct KmMetadataDiff {
    pub expected_pkg: String,
    pub actual_pkg: String,
    pub diffs: FailureCollector,
    pub expected_pkg_km: Inferred,
    pub actual_pkg_km: Inferred,
}

impl KmMetadataDiff {
    pub fn new(expected_pkg: String, actual_pkg: String, diffs: FailureCollector) -> Self {
        Self { expected_pkg, actual_pkg, diffs, expected_pkg_km: expected_pkg.replace(".".to_owned(), "/".to_owned()), actual_pkg_km: actual_pkg.replace(".".to_owned(), "/".to_owned()) }
    }

    pub fn compare(&self, expected: Class<KotlinAny>, actual: Class<KotlinAny>) {
        let exp_class_metadata = expected.annotations.filter_is_instance();
        let act_class_metadata = actual.annotations.filter_is_instance();
        if exp_class_metadata.is_empty() && act_class_metadata.is_empty() { return };
        let expected_parsed_metadata_list = exp_class_metadata.todo!("translate CallExpression at Kotlin line 64");
        if expected_parsed_metadata_list.len() != 1 {
            todo!("map exception to Result at Kotlin line 66");
        };
        let expected_parsed_metadata = expected_parsed_metadata_list.first();
        let actual_parsed_metadata_list = act_class_metadata.todo!("translate CallExpression at Kotlin line 72");
        if !self.diffs.is_equal_to(actual_parsed_metadata_list.len(), 1, "NUM_METADATA_ANNOTATIONS".to_owned()) { return };
        let actual_parsed_metadata = actual_parsed_metadata_list.first();
        todo!("translate WhenExpression at Kotlin line 76");
    }

    fn compare_km_classes(&self, expected: KmClass, actual: KmClass) {
        self.diffs.is_equal_to(expected.modality, actual.modality, "KM_CLASS_MODALITY_AGREES".to_owned());
        self.diffs.is_equal_to(expected.visibility, actual.visibility, "KM_CLASS_VISIBILITY_AGREES".to_owned());
        self.diffs.is_equal_to(expected.kind, actual.kind, "KM_CLASS_KIND_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_inner, actual.is_inner, "KM_CLASS_IS_INNER_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_data, actual.is_data, "KM_CLASS_IS_DATA_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_external, actual.is_external, "KM_CLASS_IS_EXTERNAL_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_expect, actual.is_expect, "KM_CLASS_IS_EXPECT_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_value, actual.is_value, "KM_CLASS_IS_VALUE_AGREES".to_owned());
        self.diffs.is_equal_to(expected.is_fun_interface, actual.is_fun_interface, "KM_CLASS_IS_FUN_INTERFACE_AGREES".to_owned());
        if actual.has_enum_entries && !expected.has_enum_entries {
            self.diffs.is_equal_to(expected.has_enum_entries, actual.has_enum_entries, "KM_CLASS_HAS_ENUM_ENTRIES_AGREES".to_owned());
        };
        self.diffs.is_equal_to(expected.has_annotations, actual.has_annotations, "KM_CLASS_HAS_ANNOTATIONS_AGREES".to_owned());
        self.diffs.is_equal_to(expected.name.replace(self.expected_pkg_km, self.actual_pkg_km), actual.name, "KM_CLASS_NAMES_AGREE".to_owned());
        self.diffs.contains_exactly_elements_in(expected.supertypes.todo!("translate CallExpression at Kotlin line 131"), actual.supertypes.todo!("translate CallExpression at Kotlin line 132"), "KM_CLASS_SUPERTYPES_AGREE".to_owned());
        compare_elements(expected.constructors.todo!("translate CallExpression at Kotlin line 137"), actual.constructors.todo!("translate CallExpression at Kotlin line 138"), "CONSTRUCTORS".to_owned());
        compare_elements(expected.functions.todo!("translate CallExpression at Kotlin line 142"), actual.functions.todo!("translate CallExpression at Kotlin line 143"), "FUNCTIONS".to_owned());
        compare_elements(expected.properties.todo!("translate CallExpression at Kotlin line 147"), actual.properties.todo!("translate CallExpression at Kotlin line 156"), "PROPERTIES".to_owned());
        self.diffs.contains_exactly_elements_in(expected.nested_classes.sorted(), actual.nested_classes.sorted(), "KM_NESTED_CLASSES_AGREE".to_owned());
        self.diffs.contains_exactly_elements_in(expected.enum_entries, actual.enum_entries, "KM_ENUM_ENTRIES_AGREE".to_owned());
    }

    fn compare_elements(&self, expected: Vec<Comparable>, actual: Vec<Comparable>, type_for_msg: String) {
        let expected_sorted = expected.todo!("translate CallExpression at Kotlin line 172");
        let expected_ids = expected_sorted.todo!("translate CallExpression at Kotlin line 173");
        let actual_sorted = actual.todo!("translate CallExpression at Kotlin line 174");
        let actual_ids = actual_sorted.todo!("translate CallExpression at Kotlin line 175");
        self.diffs.contains_exactly_elements_in(expected_ids, actual_ids, format!("KM_CLASS_{}_AGREE", type_for_msg));
        let expected_filtered = expected_sorted.todo!("translate CallExpression at Kotlin line 178");
        let actual_filtered = actual_sorted.todo!("translate CallExpression at Kotlin line 179");
        todo!("translate ForExpression at Kotlin line 180");
    }

    fn update_signature_pkg(&self, sig: Option<JvmMethodSignature>) -> Option<JvmMethodSignature> { todo!("translate SafeQualifiedExpression at Kotlin line 198") }

    fn update_signature_pkg(&self, sig: Option<JvmFieldSignature>) -> Option<JvmFieldSignature> { todo!("translate SafeQualifiedExpression at Kotlin line 200") }

    fn update_pkg(&self, s: String) -> String { s.replace(self.expected_pkg_km, self.actual_pkg_km) }

    fn km_type_to_string(&self, km_type: KmType, include_variance: bool) -> String { todo!("translate CallExpression at Kotlin line 208") }
}

pub struct KmMetadataDiff_Comparable {
    pub id: String,
    pub checks: HashMap<String, Option<KotlinAny>>,
}

impl KmMetadataDiff_Comparable {
    pub fn new(id: String, checks: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { id, checks }
    }
}

pub struct KmMetadataDiff_Companion {

}

impl KmMetadataDiff_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn parse_metadata(&self, metadata: Metadata) -> KotlinClassMetadata { KotlinClassMetadata::read_strict(metadata) }
}
