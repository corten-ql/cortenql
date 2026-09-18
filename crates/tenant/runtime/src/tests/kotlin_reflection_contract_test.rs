// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/reflection/KotlinReflectionContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::field_coordinate::FieldCoordinate;
use vd_tenant_api::selection_set::SelectionSet;

// Kotlin line 23
pub struct KotlinReflectionContractTest {

}

impl KotlinReflectionContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn owned_selections_are_available_through_the_public_api_without_mat(&self) {
        assert_owned_selections();
    }

    pub fn owned_selections_are_available_through_the_public_api_with_mat(&self) {
        todo!("translate CallExpression at Kotlin line 150");
        assert_owned_selections();
    }

    fn assert_owned_selections(&self) {
        let capture = OwnedSelectionsCapture::new();
        execute(todo!("translate StringTemplateExpression at Kotlin line 162").trim_indent(), map_of(todo!("translate BinaryExpression at Kotlin line 184"), todo!("translate BinaryExpression at Kotlin line 185")), capture).todo!("translate CallExpression at Kotlin line 188");
        assert!(capture.field.contains(OwnedSelectionPayload::fields::local));
        assert_false(capture.field.contains(OwnedSelectionPayload::fields::delegated));
        assert_eq!(set_of("local".to_owned(), "child".to_owned(), "contact".to_owned()).todo!("translate CallExpression at Kotlin line 211"), capture.field.selected_field_coordinates());
        let contact = capture.field.selection_set_for(OwnedSelectionPayload::fields::contact);
        assert_false(contact.contains(OwnedSelectionContact::fields::label));
        let child = capture.field.selection_set_for(OwnedSelectionPayload::fields::child);
        assert!(child.contains(OwnedSelectionChild::fields::kept));
        assert_false(child.contains(OwnedSelectionChild::fields::delegated));
        assert_false(capture.node.contains(OwnedSelectionNode::fields::id));
        assert!(capture.node.contains(OwnedSelectionNode::fields::local));
        assert_false(capture.node.contains(OwnedSelectionNode::fields::delegated));
        assert_eq!(set_of(FieldCoordinate::new("OwnedSelectionNode".to_owned(), "local".to_owned())), capture.node.selected_field_coordinates());
        assert!(capture.scalar_uses_no_selections);
    }
}

pub struct KotlinReflectionContractTest_OwnedSelectionsCapture {
    pub field: SelectionSet<OwnedSelectionPayload>,
    pub node: SelectionSet<OwnedSelectionNode>,
    pub scalar_uses_no_selections: bool,
}

impl KotlinReflectionContractTest_OwnedSelectionsCapture {
    pub fn new() -> Self {
        Self { field: todo!("derive property at Kotlin line 25"), node: todo!("derive property at Kotlin line 26"), scalar_uses_no_selections: false }
    }
}

pub struct KotlinReflectionContractTest_Query_CategoryResolver {

}

impl KotlinReflectionContractTest_Query_CategoryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Category::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 33")::build() }
}

pub struct KotlinReflectionContractTest_Query_ShelfResolver {

}

impl KotlinReflectionContractTest_Query_ShelfResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Shelf::Builder::new(ctx)::build() }
}

pub struct KotlinReflectionContractTest_Shelf_TopProductResolver {

}

impl KotlinReflectionContractTest_Shelf_TopProductResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Product { Toy::Builder::new(ctx)::id(1)::prod_type("action_figure".to_owned())::build() }
}

pub struct KotlinReflectionContractTest_Shelf_TopProductDescriptionResolver {

}

impl KotlinReflectionContractTest_Shelf_TopProductDescriptionResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let product = ctx.get_object_value().get_top_product_or_throw();
        return todo!("translate WhenExpression at Kotlin line 61");
    }
}

pub struct KotlinReflectionContractTest_Category_ProductsResolver {

}

impl KotlinReflectionContractTest_Category_ProductsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Product> {
        let products = vec![Toy::Builder::new(ctx)::id(123)::build(), Fruit::Builder::new(ctx)::id(123)::build()];
        return products.todo!("translate CallExpression at Kotlin line 76");
    }
}

pub struct KotlinReflectionContractTest_Query_OwnedSelectionPayloadResolver {

}

impl KotlinReflectionContractTest_Query_OwnedSelectionPayloadResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> OwnedSelectionPayload {
        (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 91")).field = ctx.owned_selections();
        return OwnedSelectionPayload::Builder::new(ctx)::local("payload-local".to_owned())::child(OwnedSelectionChild::Builder::new(ctx)::kept("child-kept".to_owned())::build())::contact(OwnedSelectionLocalContact::Builder::new(ctx)::label("contact-label".to_owned())::build())::build();
    }
}

pub struct KotlinReflectionContractTest_OwnedSelectionPayload_DelegatedResolver {

}

impl KotlinReflectionContractTest_OwnedSelectionPayload_DelegatedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "payload-delegated".to_owned() }
}

pub struct KotlinReflectionContractTest_OwnedSelectionChild_DelegatedResolver {

}

impl KotlinReflectionContractTest_OwnedSelectionChild_DelegatedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "child-delegated".to_owned() }
}

pub struct KotlinReflectionContractTest_Query_OwnedSelectionNodeResolver {

}

impl KotlinReflectionContractTest_Query_OwnedSelectionNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> OwnedSelectionNode { ctx.ref_(ctx.global_id_for(OwnedSelectionNode::reflection, "node-1".to_owned())) }
}

pub struct KotlinReflectionContractTest_Query_OwnedSelectionScalarResolver {

}

impl KotlinReflectionContractTest_Query_OwnedSelectionScalarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122")).scalar_uses_no_selections = todo!("translate BinaryExpression at Kotlin line 123");
        return "scalar".to_owned();
    }
}

pub struct KotlinReflectionContractTest_OwnedSelectionNode_NodeResolver {

}

impl KotlinReflectionContractTest_OwnedSelectionNode_NodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> OwnedSelectionNode {
        (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 131")).node = ctx.owned_selections();
        return OwnedSelectionNode::Builder::new(ctx)::local("node-local".to_owned())::build();
    }
}

pub struct KotlinReflectionContractTest_OwnedSelectionNode_DelegatedResolver {

}

impl KotlinReflectionContractTest_OwnedSelectionNode_DelegatedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "node-delegated".to_owned() }
}
