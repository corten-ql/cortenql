// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/Invariants.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 9
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaInvariantOptions {
    pub allow_empty_types: bool,
}

impl SchemaInvariantOptions {
    pub fn new(allow_empty_types: bool) -> Self {
        Self { allow_empty_types }
    }
}

pub struct SchemaInvariantOptions_Companion {
    pub default: Inferred,
    pub allow_empty_types: Inferred,
}

impl SchemaInvariantOptions_Companion {
    pub fn new() -> Self {
        Self { default: SchemaInvariantOptions::new(false), allow_empty_types: SchemaInvariantOptions::new(true) }
    }
}

// Kotlin line 24
pub fn check_viaduct_schema_invariants(schema: ViaductSchema, check: FailureCollector, options: SchemaInvariantOptions) {
    check.is_equal_to(schema.types.values.len(), schema.types.len(), "TYPE_DEFS_SIZE".to_owned());
    check.is_equal_to(schema.types.entries.len(), schema.types.len(), "ENTRIES_SIZE".to_owned());
    check.is_equal_to(schema.types.keys.len(), schema.types.len(), "NAMES_SIZE".to_owned());
    check.is_equal_to(schema.types.values.todo!("translate CallExpression at Kotlin line 42").to_set(), schema.types.keys, "NAMES_SET".to_owned());
    check.is_equal_to(schema.types.entries.todo!("translate CallExpression at Kotlin line 49").to_set(), schema.types.keys, "ENTRIES_KEYS".to_owned());
    todo!("translate ForExpression at Kotlin line 54");
    todo!("translate ForExpression at Kotlin line 60");
    check_root_referential_integrity(schema, schema.query_type_def, "QUERY_ROOT_INTEGRITY".to_owned(), check);
    check_root_referential_integrity(schema, schema.mutation_type_def, "MUTATION_ROOT_INTEGRITY".to_owned(), check);
    check_root_referential_integrity(schema, schema.subscription_type_def, "SUBSCRIPTION_ROOT_INTEGRITY".to_owned(), check);
    let memberships = MembershipIndex::new(schema);
    todo!("translate ForExpression at Kotlin line 80");
}

// Kotlin line 93
pub trait MembershipIndex {
    fn schema(&self) -> ViaductSchema;
    fn union_names_by_object(&self) -> HashMap<Object, Vec<String>>;
    fn object_names_by_interface(&self) -> HashMap<Interface, Vec<String>>;
    fn identity_distinct<T>(&self, values: Vec<T>) -> Vec<T> {
        let seen = Collections::new_set_from_map(IdentityHashMap::new());
        return values.todo!("translate CallExpression at Kotlin line 115");
    }
}

// Kotlin line 119
fn check_root_referential_integrity(schema: ViaductSchema, root: Option<Object>, message: String, check: FailureCollector) {
    if root != None {
        let canonical_root = schema.types[root.name];
        check.is_not_null(canonical_root, message);
        if canonical_root != None {
            check.is_same_instance_as(canonical_root, root, message);
        };
    };
}

// Kotlin line 134
fn check_back_pointer_invariants(def: TypeDef, check: FailureCollector) {
    todo!("translate WhenExpression at Kotlin line 138");
}

// Kotlin line 164
pub fn check_type_expr_referential_integrity(schema: ViaductSchema, type_: TypeExpr<KotlinAny>, check: FailureCollector) {
    let n = type_.base_type_def.name;
    check.is_same_instance_as(todo!("translate PostfixExpression at Kotlin line 170"), type_.base_type_def, "TYPE_EXPR_BASE_INTEGRITY".to_owned());
    check.is_same_instance_as(todo!("translate PostfixExpression at Kotlin line 171"), type_.unwrap_lists().base_type_def, "TYPE_EXPR_UNWRAP_INTEGRITY".to_owned());
}

// Kotlin line 174
pub fn check_extension_referential_integrity(schema: ViaductSchema, containing_def: TypeDef, all_expected_members: Vec<KotlinAny>, all_expected_supers: Option<Vec<Interface>>, check: FailureCollector) {
    todo!("translate ForExpression at Kotlin line 181");
    let all_actual_members = containing_def.extensions.todo!("translate CallExpression at Kotlin line 194");
    check.contains_no_duplicates(all_actual_members.todo!("translate CallExpression at Kotlin line 195"), "EXTENSION_MEMBERS_NO_DUPLICATES".to_owned());
    check.contains_exactly_elements_in(all_expected_members, all_actual_members, "EXTENSION_MEMBERS_EXHAUSTIVE".to_owned());
    if all_expected_supers != None {
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 198");
        let all_actual_supers = containing_def.extensions.todo!("translate CallExpression at Kotlin line 199");
        check.contains_no_duplicates(all_actual_supers.todo!("translate CallExpression at Kotlin line 200"), "EXTENSION_SUPERS_NO_DUPLICATES".to_owned());
        check.contains_exactly_elements_in(all_expected_supers, all_actual_supers, "EXTENSION_SUPERS_EXHAUSTIVE".to_owned());
    };
}

// Kotlin line 205
fn check_referential_integrity(schema: ViaductSchema, def: TypeDef, memberships: MembershipIndex, check: FailureCollector) {
    check.is_same_instance_as(todo!("translate PostfixExpression at Kotlin line 211"), def, "DEF_INTEGRITY".to_owned());
    check.is_same_instance_as(schema, def.containing_schema, "DEF_SCHEMA_INTEGRITY".to_owned());
    check_type_expr_referential_integrity(schema, def.as_type_expr(), check);
    def.possible_object_types.todo!("translate CallExpression at Kotlin line 214");
    check_possible_object_types_invariants(def, memberships, check);
    let all_expected_supers = todo!("translate WhenExpression at Kotlin line 220");
    if todo!("translate IsExpression at Kotlin line 224") {
        check_extension_referential_integrity(schema, def, def.values, all_expected_supers, check);
        check.is_null(def.value("".to_owned()), "ENUM_UNKNOWN_VALUE".to_owned());
        def.values.todo!("translate CallExpression at Kotlin line 227");
    };
    if todo!("translate IsExpression at Kotlin line 236") {
        check_extension_referential_integrity(schema, def, def.fields, all_expected_supers, check);
        check.is_null(def.field("".to_owned()), "RECORD_UNKNOWN_FIELD".to_owned());
        def.fields.todo!("translate CallExpression at Kotlin line 245");
    };
    if todo!("translate IsExpression at Kotlin line 260") {
        def.supers.todo!("translate CallExpression at Kotlin line 261");
        if todo!("translate IsExpression at Kotlin line 262") {
            def.unions.todo!("translate CallExpression at Kotlin line 263");
            let expected_unions = memberships.union_names_by_object[def].or_empty();
            check.contains_exactly_elements_in(expected_unions, def.unions.todo!("translate CallExpression at Kotlin line 265"), "OBJECT_UNIONS".to_owned());
        };
    };
    if todo!("translate IsExpression at Kotlin line 269") {
        check_extension_referential_integrity(schema, def, def.possible_object_types, all_expected_supers, check);
    };
}

// Kotlin line 274
fn check_possible_object_types_invariants(def: TypeDef, memberships: MembershipIndex, check: FailureCollector) {
    let expected_names = todo!("translate WhenExpression at Kotlin line 280");
    check.contains_no_duplicates(def.possible_object_types.todo!("translate CallExpression at Kotlin line 287"), "POSSIBLE_OBJECT_TYPES_NO_DUPLICATES".to_owned());
    check.contains_exactly_elements_in(expected_names, def.possible_object_types.todo!("translate CallExpression at Kotlin line 290"), "POSSIBLE_OBJECT_TYPES_EXHAUSTIVE".to_owned());
    if todo!("translate IsExpression at Kotlin line 293") {
        check.is_equal_to(1, def.possible_object_types.len(), "OBJECT_HAS_ONE_POSSIBLE_TYPE".to_owned());
        todo!("translate SafeQualifiedExpression at Kotlin line 295");
    };
}

// Kotlin line 301
fn check_empty_list_invariants(def: TypeDef, check: FailureCollector) {
    todo!("translate WhenExpression at Kotlin line 306");
}

// Kotlin line 320
fn check_extensions_invariants(def: TypeDef, check: FailureCollector) {
    check.is_not_empty(def.extensions, "EXTENSIONS_NOT_EMPTY".to_owned());
    let exts = def.extensions.iterator();
    check.is_true(exts.next().is_base, "FIRST_EXTENSION_IS_BASE".to_owned());
    let mut i = 1;
    todo!("translate WhileExpression at Kotlin line 328");
}

// Kotlin line 333
fn check_to_type_expr_invariants(def: TypeDef, check: FailureCollector) {
    check.is_equal_to("?".to_owned(), def.as_type_expr().unparse_wrappers(), "TO_TYPE_EXPR_NOT_NULLABLE".to_owned());
    check.is_same_instance_as(def, def.as_type_expr().base_type_def, "TO_TYPE_EXPR_BASETYPE".to_owned());
}

// Kotlin line 341
fn check_valid_schema_invariants(def: TypeDef, check: FailureCollector, options: SchemaInvariantOptions) {
    todo!("translate WhenExpression at Kotlin line 346");
}

// Kotlin line 373
fn check_misc_invariants(def: Def, check: FailureCollector) {
    if todo!("translate IsExpression at Kotlin line 377") {
        let is_simple = todo!("translate IsExpression at Kotlin line 378") || todo!("translate IsExpression at Kotlin line 378");
        check.is_equal_to(is_simple, def.is_simple, "CORRECT_IS_SIMPLE".to_owned());
        check.is_equal_to(is_simple, todo!("translate IsExpression at Kotlin line 380"), "CORRECT_SIMPLE_TYPE_ROLE".to_owned());
        let is_composite = todo!("translate IsExpression at Kotlin line 381") || todo!("translate IsExpression at Kotlin line 381") || todo!("translate IsExpression at Kotlin line 381");
        check.is_equal_to(is_composite, def.is_composite, "CORRECT_IS_COMPOUND".to_owned());
        check.is_equal_to(is_composite, todo!("translate IsExpression at Kotlin line 383"), "CORRECT_COMPOSITE_TYPE_ROLE".to_owned());
        let is_input = is_simple || todo!("translate IsExpression at Kotlin line 384");
        check.is_equal_to(is_input, todo!("translate IsExpression at Kotlin line 385"), "CORRECT_INPUT_TYPE_ROLE".to_owned());
        let is_output = todo!("translate IsExpression at Kotlin line 386");
        check.is_equal_to(is_output, def.is_output, "CORRECT_IS_OUTPUT".to_owned());
        check.is_equal_to(is_output, todo!("translate IsExpression at Kotlin line 388"), "CORRECT_OUTPUT_TYPE_ROLE".to_owned());
        todo!("translate WhenExpression at Kotlin line 389");
    } else {
        check.push_context(def.name);
    };
    todo!("translate ForExpression at Kotlin line 403");
    todo!("translate ForExpression at Kotlin line 408");
    if todo!("translate IsExpression at Kotlin line 414") {
        if def.has_default {
            check.todo!("translate CallExpression at Kotlin line 416");
        } else {
            check.todo!("translate CallExpression at Kotlin line 418");
        };
        if def.has_effective_default {
            check.todo!("translate CallExpression at Kotlin line 421");
        } else {
            check.todo!("translate CallExpression at Kotlin line 423");
        };
    };
    todo!("translate WhenExpression at Kotlin line 427");
    if todo!("translate IsExpression at Kotlin line 436") { check.pop_context() };
}
