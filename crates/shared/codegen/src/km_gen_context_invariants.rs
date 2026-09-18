// Draft only. Source core/shared/codegen/src/main/kotlin/viaduct/codegen/km/KmGenContextInvariants.kt
use std::collections::{HashMap, HashSet};
use crate::shared_utils::Ct;
use crate::common_utils::Km;
use crate::names::KmName;
use crate::common_utils::name;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 26
pub fn check_km_class_invariants(km_outer: Option<KmClass>, km_class: KmClass, check: FailureCollector) {
    let nested_names = km_class.name.split(".".to_owned());
    if 1 < nested_names.len() {
        check.is_not_null(km_outer, "NESTED_CLASSES_NEED_CONTAINER".to_owned());
        if km_outer != None {
            let outer_names = km_outer.name.split(".".to_owned());
            check.contains_exactly_elements_in(outer_names, nested_names.drop_last(1), "NESTED_CLASS_PROPER_FQN".to_owned());
            check.contains(nested_names.last(), km_outer.nested_classes, "OUTER_CLASS_KNOWS_NESTED_CLASS".to_owned());
            check.contains(km_class.kind, set_of(ClassKind::class, ClassKind::object, ClassKind::companion_object), "NESTED_CLASS_RESTRICTION: must be class or object".to_owned());
        };
    } else {
        check.is_null(km_outer, "NON_NESTED_CLASS_HAS_NO_OUTER".to_owned());
        check.contains(km_class.kind, set_of(ClassKind::class, ClassKind::enum_class, ClassKind::interface, ClassKind::object), "CLASS_KIND_RESTRICTION: class, interface, enum, or object only.".to_owned());
    };
    check.is_equal_to(Visibility::public, km_class.visibility, "CLASSES_ARE_PUBLIC".to_owned());
    check.is_not_equal_to(Modality::sealed, km_class.modality, "CLASSES_ARE_NOT_SEALED".to_owned());
    check.is_not_equal_to(Modality::open, km_class.modality, "CLASSES_ARE_NOT_OPEN".to_owned());
    if km_class.kind == ClassKind::interface {
        check.is_equal_to(Modality::abstract_, km_class.modality, "INTERFACES_ARE_ABSTRACT".to_owned());
    } else {
        check.is_equal_to(Modality::final_, km_class.modality, "CLASSES_ARE_FINAL".to_owned());
    };
    check.is_false(km_class.is_inner, "NO_INNER_CLASSES".to_owned());
    check.is_false(km_class.is_external, "NO_EXTERNAL_CLASSES".to_owned());
    check.is_false(km_class.is_expect, "NO_EXPECT_CLASSES".to_owned());
    check.is_false(km_class.is_value, "NO_VALUE_CLASSES".to_owned());
    check.is_false(km_class.is_fun_interface, "NO_FUN_CLASSES".to_owned());
    check.is_empty(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 76"), "NO_TYPE_PARAMETERS".to_owned());
    check.is_empty(km_class.type_aliases, "NO_CLASS_TYPE_ALIASES".to_owned());
    km_class.constructors.todo!("translate CallExpression at Kotlin line 82");
    if 0 < km_class.enum_entries.len() || km_class.kind == ClassKind::enum_class {
        check.is_equal_to(ClassKind::enum_class, km_class.kind, "ONLY_ENUMS_HAVE_VALUES".to_owned());
        let enum_supertypes = km_class.supertypes.todo!("translate CallExpression at Kotlin line 91");
        if check.is_equal_to(1, enum_supertypes.len(), "ENUM_SUPERTYPE_RESTRICTION: must implement kotlin/enum (only).".to_owned()) {
            let enum_supertype = enum_supertypes[0];
            if check.is_equal_to(1, enum_supertype.arguments.len(), "ENUM_SUPERTYPE_RESTRICTION: must have one argument".to_owned()) {
                let arg = enum_supertype.arguments[0];
                check.is_equal_to(KmVariance::invariant, arg.variance, "ENUM_SUPERTYPE_VARIANCE_RESTRICTION: must be invariant".to_owned());
                check.is_equal_to(KmName::new(km_class.name), todo!("translate PostfixExpression at Kotlin line 113").name, "ENUM_SYPERTYPE_PARAM_RESTRICTION: must be of self".to_owned());
            };
        };
        check.contains_no_duplicates(km_class.enum_entries, "ENUM_ENTRIES_UNIQUE".to_owned());
        check.is_equal_to(1, km_class.constructors.len(), "ENUMS_HAVE_ONE_CTOR".to_owned());
        let cons = km_class.constructors[0];
        check.is_equal_to(Visibility::private, cons.visibility, "ENUM_CTOR_PRIVATE".to_owned());
        check.is_equal_to(JvmMethodSignature::new("<init>".to_owned(), "(Ljava/lang/String;I)V".to_owned()), cons.signature, "ENUM_CTOR_CORRECT_SIGNATURE".to_owned());
    };
    check.is_empty(km_class.sealed_subclasses, "NO_CLASS_SEALEDSUBCLASSES".to_owned());
    check.is_null(km_class.inline_class_underlying_property_name, "NO_INLINE_CLASS_PROPERTY".to_owned());
    check.is_null(km_class.inline_class_underlying_type, "NO_INLINE_CLASS_TYPE".to_owned());
}

// Kotlin line 135
pub fn check_km_constructor_invariants(km_class: KmClass, km_cons: KmConstructor, check: FailureCollector) {
    check.is_equal_to("<init>".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 141"), "CONSTRUCTOR_NAME_IS_INIT".to_owned());
    let unsupported_param_types = vec![Ct::byte, Ct::char, Ct::float];
    todo!("translate ForExpression at Kotlin line 143");
}
