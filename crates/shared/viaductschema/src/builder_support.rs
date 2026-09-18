// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/BuilderSupport.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::bit_vector::BitVector;
use vd_shared_utils::h_map::HMap;

// Kotlin line 8
pub struct DefinitionBuilder {
    pub name: String,
    pub state: Inferred,
}

impl DefinitionBuilder {
    pub fn new(name: String) -> Self {
        Self { name, state: BuilderElementState::new(self) }
    }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}

// Kotlin line 20
pub struct TypeExprBuilder {
    pub base_type_name: String,
    pub base_type_nullable: bool,
    pub list_nullabilities: Vec<bool>,
}

impl TypeExprBuilder {
    pub fn new(base_type_name: String, base_type_nullable: bool, list_nullabilities: Vec<bool>) -> Self {
        Self { base_type_name, base_type_nullable, list_nullabilities }
    }

    pub fn list(&self, nullable: bool) -> TypeExprBuilder { TypeExprBuilder::new(self.base_type_name, self.base_type_nullable, vec![nullable] + self.list_nullabilities) }

    pub fn resolve(&self, types: HashMap<String, TypeDef>) -> TypeExpr<TypeDef> {
        let base_type = todo!("translate CallExpression at Kotlin line 45");
        let list_nullable = BitVector::new(self.list_nullabilities.len());
        self.list_nullabilities.todo!("translate CallExpression at Kotlin line 49");
        return ViaductSchema::TypeExpr::new(base_type, self.base_type_nullable, list_nullable);
    }
}

// Kotlin line 58
pub struct AppliedDirectiveBuilder {
    pub name: String,
    state: Inferred,
    pub arguments: Inferred,
}

impl AppliedDirectiveBuilder {
    pub fn new(name: String) -> Self {
        Self { name, state: BuilderOwnership::new(self), arguments: linked_map_of() }
    }

    pub fn add_argument(&self, name: String, value: Literal) -> AppliedDirectiveBuilder { todo!("translate CallExpression at Kotlin line 75") }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.state.claim(owner) }
}

// Kotlin line 82
pub struct BuilderElementState {
    builder: KotlinAny,
    ownership: Inferred,
    holder_builder: Inferred,
    base_holder: Inferred,
    has_holder_values: bool,
    pub description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub default_value: Option<Literal>,
    pub applied_directives: Inferred,
}

impl BuilderElementState {
    pub fn new(builder: KotlinAny) -> Self {
        Self { builder, ownership: BuilderOwnership::new(builder), holder_builder: HMap::Builder::new(), base_holder: HMap::singleton(None), has_holder_values: false, description: None, source_location: None, default_value: None, applied_directives: vec![] }
    }

    pub fn claim(&self, owner: KotlinAny) -> Inferred { self.ownership.claim(owner) }

    pub fn add_applied_directive(&self, directive: AppliedDirectiveBuilder) {
        directive.claim(self.builder);
        self.applied_directives.add(directive);
    }

    pub fn put<T>(&self, key: Key<T>, value: T) {
        self.holder_builder.put(key, value);
        self.has_holder_values = true;
    }

    pub fn copy_holder(&self, holder: HMap) {
        todo!("translate CallExpression at Kotlin line 111");
        self.base_holder = holder;
    }

    pub fn build_holder(&self) -> HMap {
        if !self.has_holder_values {
            return self.base_holder;
        };
        let values = self.holder_builder.build();
        let fallback = self.base_holder;
        return todo!("translate ObjectLiteralExpression at Kotlin line 123");
    }
}

// Kotlin line 136
pub struct BuilderOwnership {
    builder: KotlinAny,
    owner: Option<KotlinAny>,
}

impl BuilderOwnership {
    pub fn new(builder: KotlinAny) -> Self {
        Self { builder, owner: None }
    }

    pub fn claim(&self, new_owner: KotlinAny) {
        todo!("translate CallExpression at Kotlin line 142");
        self.owner = new_owner;
    }
}

// Kotlin line 149
fn describe_builder(receiver: KotlinAny) -> String {
    let builder_name = todo!("translate WhenExpression at Kotlin line 151");
    let type_name = todo!("translate ClassLiteralExpression at Kotlin line 160").simple_name.unwrap_or_else(|| todo!("translate ClassLiteralExpression at Kotlin line 160").java.name);
    return if builder_name == None { type_name } else { format!("{}('{}')", type_name, builder_name) };
}
