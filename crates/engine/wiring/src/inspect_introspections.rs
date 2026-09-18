// Draft only. Source core/engine/wiring/src/main/kotlin/viaduct/engine/InspectIntrospections.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 12
pub struct InspectIntrospections {
    pub operation_definition: OperationDefinition,
    pub has_introspection: bool,
    pub has_non_introspection: bool,
}

impl InspectIntrospections {
    pub fn new(operation_definition: OperationDefinition, has_introspection: bool, has_non_introspection: bool) -> Self {
        Self { operation_definition, has_introspection, has_non_introspection }
    }
}

pub struct InspectIntrospections_Companion {

}

impl InspectIntrospections_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_document(&self, document: Document, operation_name: Option<String>) -> Option<InspectIntrospections> {
        let op_def: OperationDefinition = if operation_name == None {
            document.get_first_definition_of_type(todo!("translate ClassLiteralExpression at Kotlin line 34").java).or_else(None);
        } else {
            document.get_operation_definition(operation_name).or_else(None);
        }.unwrap_or_else(|| return None);
        return todo!("translate TryExpression at Kotlin line 39");
    }

    fn inspect_introspection(&self, selections: Vec<Selection<KotlinAny>>, fragments_by_name: LazyFragMap) -> (bool, bool) {
        let mut has_introspection = false;
        let mut has_non_introspection = false;
        todo!("translate ForExpression at Kotlin line 57");
        return Pair::new(has_introspection, has_non_introspection);
    }
}

// Kotlin line 98
pub struct LazyFragMapNotFoundException {

}

impl LazyFragMapNotFoundException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 100
pub struct LazyFragMap {
    pub doc: Document,
    frags_by_name: HashMap<String, FragmentDefinition>,
    def_iter: Inferred,
}

impl LazyFragMap {
    pub fn new(doc: Document) -> Self {
        Self { doc, frags_by_name: todo!("derive property at Kotlin line 101"), def_iter: doc.definitions.iterator() }
    }

    pub fn find(&self, frag_name: String) -> Option<FragmentDefinition> {
        if !todo!("translate CallableReferenceExpression at Kotlin line 105").is_initialized {
            self.frags_by_name = HashMap::new();
        };
        todo!("translate SafeQualifiedExpression at Kotlin line 110");
        todo!("translate WhileExpression at Kotlin line 113");
        todo!("map exception to Result at Kotlin line 124");
    }
}
