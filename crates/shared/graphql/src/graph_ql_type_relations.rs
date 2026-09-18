// Draft only. Source core/shared/graphql/src/main/kotlin/viaduct/graphql/utils/GraphQLTypeRelations.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::masked_set::MaskedSet;

// Kotlin line 14
pub struct GraphQLTypeRelations {
    pub schema_types: Vec<GraphQLType>,
    possible_types: HashMap<GraphQLCompositeType, HashSet<GraphQLCompositeType>>,
    possible_object_types: HashMap<GraphQLCompositeType, MaskedSet<GraphQLObjectType>>,
    spreadable_types: HashMap<GraphQLCompositeType, HashSet<GraphQLCompositeType>>,
}

impl GraphQLTypeRelations {
    pub fn new(schema_types: Vec<GraphQLType>) -> Self {
        Self { schema_types, possible_types: HashMap::new(), possible_object_types: todo!("derive property at Kotlin line 25"), spreadable_types: HashMap::new() }
    }

    fn ignore(&self, type_: GraphQLType) -> bool { todo!("translate IsExpression at Kotlin line 119") && type_.name == "VIADUCT_IGNORE".to_owned() }

    fn collect_interfaces(&self, type_: GraphQLImplementingType) -> HashSet<GraphQLInterfaceType> {
        let self_ = if todo!("translate IsExpression at Kotlin line 122") { set_of(type_) } else { HashSet::new() };
        return self_ + type_.interfaces.todo!("translate CallExpression at Kotlin line 128").to_set();
    }

    pub fn spreadable_types(&self, parent_type: GraphQLCompositeType) -> HashSet<GraphQLCompositeType> { todo!("translate CallExpression at Kotlin line 136") }

    pub fn is_spreadable(&self, parent_type: GraphQLCompositeType, fragment_type: GraphQLCompositeType) -> bool {
        let unwrapped_parent = GraphQLTypeUtil::unwrap_all_as(parent_type);
        let unwrapped_fragment = GraphQLTypeUtil::unwrap_all_as(fragment_type);
        todo!("translate CallExpression at Kotlin line 165");
        todo!("translate CallExpression at Kotlin line 166");
        return spreadable_types(unwrapped_parent).contains(unwrapped_fragment);
    }

    pub fn relation_unwrapped(&self, a: GraphQLCompositeType, b: GraphQLCompositeType) -> Relation {
        if a == b { return GraphQLTypeRelation::same };
        let a_children = todo!("translate CallExpression at Kotlin line 180");
        if a_children.contains(b) {
            return GraphQLTypeRelation::wider_than;
        };
        let b_children = todo!("translate CallExpression at Kotlin line 185");
        if b_children.contains(a) {
            return GraphQLTypeRelation::narrower_than;
        };
        if is_spreadable(a, b) {
            return GraphQLTypeRelation::coparent;
        };
        return GraphQLTypeRelation::none;
    }

    pub fn relation(&self, a: GraphQLType, b: GraphQLType) -> Relation {
        let au = GraphQLTypeUtil::unwrap_all(a);
        let bu = GraphQLTypeUtil::unwrap_all(b);
        if au == bu {
            return GraphQLTypeRelation::same;
        } else { if todo!("translate IsExpression at Kotlin line 214") && todo!("translate IsExpression at Kotlin line 214") {
            return relation_unwrapped(au, bu);
        } };
        return GraphQLTypeRelation::none;
    }

    pub fn possible_object_types(&self, type_: GraphQLCompositeType) -> MaskedSet<GraphQLObjectType> { todo!("translate PostfixExpression at Kotlin line 222") }
}

// Kotlin line 225
pub struct GraphQLTypeRelation {

}

impl GraphQLTypeRelation {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait GraphQLTypeRelation_Relation {

}

pub struct GraphQLTypeRelation_Same {

}

impl GraphQLTypeRelation_Same {
    pub fn new() -> Self {
        Self {  }
    }
}

pub trait GraphQLTypeRelation_WiderThan {

}

pub struct GraphQLTypeRelation_NarrowerThan {

}

impl GraphQLTypeRelation_NarrowerThan {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLTypeRelation_Coparent {

}

impl GraphQLTypeRelation_Coparent {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct GraphQLTypeRelation_None {

}

impl GraphQLTypeRelation_None {
    pub fn new() -> Self {
        Self {  }
    }
}
