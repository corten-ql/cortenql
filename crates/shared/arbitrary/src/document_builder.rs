// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/DocumentBuilder.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 27
pub type GJSelection = Selection<KotlinAny>;

// Kotlin line 29
pub struct Fragments {
    schemas: Schemas,
    fragments_by_name: HashMap<String, FragmentDef>,
    fragments_by_type: HashMap<GraphQLCompositeType, Vec<FragmentDef>>,
    pub fragments: Vec<FragmentDef>,
}

impl Fragments {
    pub fn new(schemas: Schemas, fragments_by_name: HashMap<String, FragmentDef>, fragments_by_type: HashMap<GraphQLCompositeType, Vec<FragmentDef>>) -> Self {
        Self { schemas, fragments_by_name, fragments_by_type, fragments: todo!("derive property at Kotlin line 34") }
    }

    pub fn get(&self, key: String) -> Option<FragmentDef> { self.fragments_by_name[key] }

    pub fn spreadable_fragments(&self, sb: SelectionsBuilder, type_: GraphQLCompositeType) -> Vec<FragmentDef> { self.fragments_by_type.todo!("translate CallExpression at Kotlin line 43").todo!("translate CallExpression at Kotlin line 45") }

    pub fn add(&self, fragment: FragmentDef) {
        todo!("translate CallExpression at Kotlin line 50");
        self.fragments_by_name += (todo!("translate BinaryExpression at Kotlin line 53"));
        let frag_type = self.schemas.schema.get_type_as(fragment.type_condition.name);
        if !self.fragments_by_type.contains(frag_type) { self.fragments_by_type[frag_type] = vec![] };
        todo!("translate PostfixExpression at Kotlin line 57") += fragment;
    }

    pub fn plus_assign(&self, fragment: FragmentDef) -> Inferred { add(fragment) }
}

// Kotlin line 63
pub struct Variables {
    schemas: Schemas,
    variables_by_name: HashMap<String, VariableDefinition>,
    matcher: Inferred,
    pub variables: Vec<VariableDefinition>,
}

impl Variables {
    pub fn new(schemas: Schemas, variables_by_name: HashMap<String, VariableDefinition>) -> Self {
        Self { schemas, variables_by_name, matcher: VariablesTypesMatcher::new(), variables: todo!("derive property at Kotlin line 69") }
    }

    pub fn get(&self, name: String) -> Option<VariableDefinition> { self.variables_by_name[name] }

    pub fn variables_for_type(&self, location_type: GraphQLInputType, location_default: Option<Value<KotlinAny>>) -> Vec<VariableDefinition> { self.variables.todo!("translate CallExpression at Kotlin line 78") }

    pub fn add(&self, variable: VariableDefinition) {
        todo!("translate CallExpression at Kotlin line 106");
        self.variables_by_name += (todo!("translate BinaryExpression at Kotlin line 109"));
    }
}

// Kotlin line 113
pub struct IncrementalLabels {
    set: HashSet<String>,
}

impl IncrementalLabels {
    pub fn new(set: HashSet<String>) -> Self {
        Self { set }
    }

    pub fn contains(&self, label: String) -> Inferred { todo!("translate BinaryExpression at Kotlin line 120") }

    pub fn add(&self, label: String) {
        self.set += label;
    }
}

// Kotlin line 127
pub trait Selection {
    fn gj_selection(&self) -> GJSelection;
    fn flatten(&self) -> Vec<FieldSelection>;
}

// Kotlin line 138
pub struct FieldSelection {
    pub key: FieldKey,
    pub gj_selection: Field,
    pub merge_key_tree: Option<KeyTree>,
}

impl FieldSelection {
    pub fn new(key: FieldKey, gj_selection: Field, merge_key_tree: Option<KeyTree>) -> Self {
        Self { key, gj_selection, merge_key_tree }
    }

    pub fn flatten(&self) -> Vec<FieldSelection> { vec![self] }
}

pub struct FieldSelection_Companion {

}

impl FieldSelection_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, key: FieldKey, selections: Option<SelectionsBuilder>, directives: Vec<Directive>) -> FieldSelection {
        let field = Field::new_field()::name(key.field_name)::alias(key.alias)::arguments(key.arguments.todo!("translate CallExpression at Kotlin line 157").to_list())::selection_set(todo!("translate SafeQualifiedExpression at Kotlin line 158"))::directives(directives)::build();
        return FieldSelection::new(key, field, todo!("translate SafeQualifiedExpression at Kotlin line 161"));
    }
}

// Kotlin line 166
#[derive(Debug, Clone, PartialEq)]
pub struct InlineFragmentSelection {
    pub gj_selection: InlineFragment,
    selections: Vec<Selection>,
}

impl InlineFragmentSelection {
    pub fn new(gj_selection: InlineFragment, selections: Vec<Selection>) -> Self {
        Self { gj_selection, selections }
    }

    pub fn flatten(&self) -> Vec<FieldSelection> { self.selections.todo!("translate CallExpression at Kotlin line 184") }
}

// Kotlin line 187
#[derive(Debug, Clone, PartialEq)]
pub struct FragmentSpreadSelection {
    pub gj_selection: FragmentSpread,
    selections: Vec<Selection>,
}

impl FragmentSpreadSelection {
    pub fn new(gj_selection: FragmentSpread, selections: Vec<Selection>) -> Self {
        Self { gj_selection, selections }
    }

    pub fn flatten(&self) -> Vec<FieldSelection> { self.selections.todo!("translate CallExpression at Kotlin line 204") }
}

// Kotlin line 207
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentBuilder {
    pub schemas: Schemas,
    pub fragments: Fragments,
    pub incremental_labels: IncrementalLabels,
    pub operations: Vec<OperationDefinition>,
}

impl DocumentBuilder {
    pub fn new(schemas: Schemas, fragments: Fragments, incremental_labels: IncrementalLabels, operations: Vec<OperationDefinition>) -> Self {
        Self { schemas, fragments, incremental_labels, operations }
    }

    pub fn add(&self, operation_definition: OperationDefinition) {
        todo!("translate CallExpression at Kotlin line 217");
        self.operations += operation_definition;
    }

    pub fn build(&self) -> Document { Document::new(self.operations + self.fragments.fragments.todo!("translate CallExpression at Kotlin line 223")) }
}

// Kotlin line 226
#[derive(Debug, Clone, PartialEq)]
pub struct ArgumentKey {
    repr: String,
    pub arg: Argument,
}

impl ArgumentKey {
    pub fn new(repr: String, arg: Argument) -> Self {
        Self { repr, arg }
    }

    pub fn to_string(&self) -> String { self.repr }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool { self.repr == todo!("translate SafeQualifiedExpression at Kotlin line 234") }

    pub fn hash_code(&self) -> i32 { self.repr.hash_code() }
}

// Kotlin line 239
#[derive(Debug, Clone, PartialEq)]
pub struct FieldKey {
    pub field_name: String,
    pub alias: Option<String>,
    pub arguments: HashSet<ArgumentKey>,
    pub field_type: TypeExpr,
    pub result_key: String,
}

impl FieldKey {
    pub fn new(field_name: String, alias: Option<String>, arguments: HashSet<ArgumentKey>, field_type: TypeExpr) -> Self {
        Self { field_name, alias, arguments, field_type, result_key: todo!("derive property at Kotlin line 245") }
    }

    pub fn to_string(&self) -> String { todo!("translate CallExpression at Kotlin line 248") }
}

// Kotlin line 264
#[derive(Debug, Clone, PartialEq)]
pub struct TypeExpr {
    pub type_: GraphQLNamedType,
    pub list_null_hash: i32,
    pub name: String,
}

impl TypeExpr {
    pub fn new(type_: GraphQLNamedType, list_null_hash: i32) -> Self {
        Self { type_, list_null_hash, name: type_.name }
    }
}

pub struct TypeExpr_Companion {

}

impl TypeExpr_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, type_: GraphQLOutputType) -> TypeExpr {
        todo!("translate NamedFunction at Kotlin line 280");
        return loop_(1, type_);
    }
}

// Kotlin line 306
pub fn key(receiver: GraphQLFieldDefinition, alias: Option<String>, arguments: HashSet<Argument>) -> FieldKey { FieldKey::new(name, alias, arguments.map(todo!("translate CallableReferenceExpression at Kotlin line 309")).to_set(), TypeExpr::new(type_)) }

// Kotlin line 311
#[derive(Debug, Clone, PartialEq)]
pub struct FragmentDef {
    pub name: String,
    pub type_condition: GraphQLCompositeType,
    pub def: FragmentDefinition,
    pub sb: SelectionsBuilder,
    pub variables: Vec<VariableDefinition>,
}

impl FragmentDef {
    pub fn new(name: String, type_condition: GraphQLCompositeType, def: FragmentDefinition, sb: SelectionsBuilder, variables: Vec<VariableDefinition>) -> Self {
        Self { name, type_condition, def, sb, variables }
    }
}

pub struct FragmentDef_Companion {

}

impl FragmentDef_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, name: String, type_condition: GraphQLCompositeType, sb: SelectionsBuilder, variables: Vec<VariableDefinition>, directives: Vec<Directive>) -> FragmentDef {
        let def = FragmentDefinition::new_fragment_definition()::name(name)::type_condition(TypeName::new(type_condition.name))::selection_set(sb.build())::directives(directives)::build();
        return FragmentDef::new(name, type_condition, def, sb, variables);
    }
}

// Kotlin line 338
pub struct KeyTree {
    map: HashMap<FieldKey, Option<KeyTree>>,
    result_name_to_key: HashMap<String, FieldKey>,
    pub keys: HashSet<FieldKey>,
}

impl KeyTree {
    pub fn new(map: HashMap<FieldKey, Option<KeyTree>>, result_name_to_key: HashMap<String, FieldKey>) -> Self {
        Self { map, result_name_to_key, keys: todo!("derive property at Kotlin line 359") }
    }

    pub fn get(&self, key: FieldKey) -> Option<KeyTree> { self.map[key] }

    pub fn to_map(&self) -> HashMap<FieldKey, Option<HashMap<FieldKey, Option<KotlinAny>>>> { self.map.todo!("translate CallExpression at Kotlin line 355") }

    pub fn is_empty(&self) -> bool { self.map.is_empty() }

    pub fn clone(&self) -> KeyTree {
        let new = KeyTree::new();
        new.merge(self);
        return new;
    }

    pub fn check_cycles(&self) {
        todo!("translate NamedFunction at Kotlin line 368");
        loop_(vec![], self);
    }

    pub fn merge(&self, key: FieldKey, value: Option<KeyTree>) {
        if self.map.contains(key) {
            let extant = self.map[key];
            check_value_types(extant, value);
            todo!("translate SafeQualifiedExpression at Kotlin line 394");
        } else {
            write(key, value);
        };
    }

    pub fn merge(&self, other: KeyTree) -> KeyTree {
        other.map.todo!("translate CallExpression at Kotlin line 402");
        return self;
    }

    fn write(&self, key: FieldKey, value: Option<KeyTree>) {
        todo!("translate CallExpression at Kotlin line 418");
        self.map[key] = todo!("translate SafeQualifiedExpression at Kotlin line 421");
        self.result_name_to_key[key.result_key] = key;
    }

    pub fn can_merge(&self, key: FieldKey) -> bool { todo!("translate SafeQualifiedExpression at Kotlin line 425").unwrap_or_else(|| true) }

    pub fn can_merge(&self, key: FieldKey, value: Option<KeyTree>) -> bool {
        if !can_merge(key) { return false };
        if self.map.contains_key(key) {
            let extant = self.map[key];
            check_value_types(extant, value);
            if extant != None {
                return extant.can_merge(todo!("translate PostfixExpression at Kotlin line 436"));
            };
        };
        return true;
    }

    pub fn can_merge(&self, other: KeyTree) -> bool { other.map.todo!("translate CallExpression at Kotlin line 443") }

    fn check_value_types(&self, extant: Option<KeyTree>, value: Option<KeyTree>) {
        todo!("translate CallExpression at Kotlin line 460");
    }
}

pub struct KeyTree_Companion {

}

impl KeyTree_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, key: FieldKey) -> KeyTree {
        let value = if todo!("translate IsExpression at Kotlin line 471") {
            KeyTree::new();
        } else {
            None;
        };
        return KeyTree::new()::todo!("translate CallExpression at Kotlin line 476");
    }
}

// Kotlin line 481
pub struct SelectionsBuilder {
    mutable_selections: Vec<Selection>,
    pub merge_key_tree: KeyTree,
    pub is_empty: bool,
    pub selections: Vec<Selection>,
}

impl SelectionsBuilder {
    pub fn new(mutable_selections: Vec<Selection>, merge_key_tree: KeyTree) -> Self {
        Self { mutable_selections, merge_key_tree, is_empty: todo!("derive property at Kotlin line 513"), selections: todo!("derive property at Kotlin line 516") }
    }

    pub fn can_add(&self, key: FieldKey) -> bool { self.merge_key_tree.can_merge(KeyTree::new(key)) }

    pub fn can_add(&self, selection: Selection) -> bool { selection.flatten().todo!("translate CallExpression at Kotlin line 533") }

    pub fn field_selections(&self) -> Vec<FieldSelection> { self.selections.todo!("translate CallExpression at Kotlin line 541") }

    pub fn add(&self, selection: Selection) {
        todo!("translate CallExpression at Kotlin line 550");
        selection.flatten().todo!("translate CallExpression at Kotlin line 555");
        self.merge_key_tree.check_cycles();
        self.mutable_selections += selection;
    }

    pub fn new_spread_scope(&self) -> SelectionsBuilder { SelectionsBuilder::new(vec![], self.merge_key_tree) }

    pub fn new_fragment_scope(&self) -> SelectionsBuilder { SelectionsBuilder::new(vec![], self.merge_key_tree.clone()) }

    pub fn new_field_scope(&self, key: FieldKey) -> SelectionsBuilder { SelectionsBuilder::new(vec![], self.merge_key_tree[key].unwrap_or_else(|| KeyTree::new(key))) }

    pub fn build(&self) -> SelectionSet { SelectionSet::new(self.selections.todo!("translate CallExpression at Kotlin line 588"))::todo!("translate CallExpression at Kotlin line 589") }
}

pub struct SelectionsBuilder_Companion {

}

impl SelectionsBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn build_key_tree(&self, f: FieldSelection) -> KeyTree { KeyTree::new()::todo!("translate CallExpression at Kotlin line 496") }

    pub fn invoke(&self, local_selections: Vec<Selection>) -> SelectionsBuilder {
        let merge_key_tree = local_selections.todo!("translate CallExpression at Kotlin line 502").map(todo!("translate CallableReferenceExpression at Kotlin line 503")).todo!("translate CallExpression at Kotlin line 504");
        return SelectionsBuilder::new(local_selections.to_mutable_list(), merge_key_tree);
    }
}
