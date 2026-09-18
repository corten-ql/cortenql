// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/DocumentBuilderTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 25
pub struct DocumentBuilderTest {

}

impl DocumentBuilderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn argument_key_equals_and_hash_code(&self) {
        let a1 = Argument::new("arg".to_owned(), NullValue::of());
        let a2 = Argument::new("arg".to_owned(), NullValue::of());
        assert_not_equals(a1, a2);
        let ak1 = ArgumentKey::new(a1);
        let ak2 = ArgumentKey::new(a2);
        assert_eq!(ak1, ak2);
        assert_eq!(ak1.hash_code(), ak2.hash_code());
        assert_eq!(a1, ak1.arg);
    }

    pub fn field_key_equality(&self) {
        todo!("translate CallExpression at Kotlin line 97");
    }

    pub fn type_expr_hash(&self) {
        assert_eq!(1, TypeExpr::new(GraphQLInt)::list_null_hash);
        assert_eq!(2, TypeExpr::new(GraphQLList::new(GraphQLInt))::list_null_hash);
        assert_eq!(3, TypeExpr::new(GraphQLNonNull::new(GraphQLInt))::list_null_hash);
        assert_eq!(4, TypeExpr::new(GraphQLList::new(GraphQLList::new(GraphQLInt)))::list_null_hash);
        assert_eq!(5, TypeExpr::new(GraphQLList::new(GraphQLNonNull::new(GraphQLInt)))::list_null_hash);
        assert_eq!(6, TypeExpr::new(GraphQLNonNull::new(GraphQLList::new(GraphQLInt)))::list_null_hash);
    }

    pub fn type_expr_equality(&self) {
        assert_eq!(TypeExpr::new(GraphQLInt), TypeExpr::new(GraphQLInt));
        assert_eq!(TypeExpr::new(GraphQLList::new(GraphQLNonNull::new(GraphQLInt))), TypeExpr::new(GraphQLList::new(GraphQLNonNull::new(GraphQLInt))));
        assert_not_equals(TypeExpr::new(GraphQLNonNull::new(GraphQLList::new(GraphQLInt))), TypeExpr::new(GraphQLList::new(GraphQLNonNull::new(GraphQLInt))));
    }

    pub fn key_tree_create_from_field_key(&self) {
        todo!("translate CallExpression at Kotlin line 189");
    }

    pub fn key_tree_can_merge(&self) {
        todo!("translate CallExpression at Kotlin line 202");
    }

    pub fn key_tree_merge(&self) {
        todo!("translate CallExpression at Kotlin line 253");
    }

    pub fn key_tree_clone(&self) {
        todo!("translate CallExpression at Kotlin line 294");
    }

    pub fn selections_builder_add_scalar_field(&self) {
        todo!("translate CallExpression at Kotlin line 309");
    }

    pub fn selections_builder_add_aliased_scalar(&self) {
        todo!("translate CallExpression at Kotlin line 317");
    }

    pub fn selections_builder_add_object_field(&self) {
        todo!("translate CallExpression at Kotlin line 326");
    }

    pub fn selections_builder_add_untyped_inline_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 344");
    }

    pub fn selections_builder_add_typed_inline_fragment(&self) {
        todo!("translate CallExpression at Kotlin line 359");
    }

    pub fn selections_builder_add_fragment_spread(&self) {
        todo!("translate CallExpression at Kotlin line 374");
    }

    pub fn selections_builder_can_add_key(&self) {
        todo!("translate CallExpression at Kotlin line 406");
    }

    pub fn selections_builder_can_add_field_scope(&self) {
        todo!("translate CallExpression at Kotlin line 427");
    }
}

pub struct DocumentBuilderTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
    pub query: Inferred,
    pub schemas: Inferred,
    pub fragments: Inferred,
    pub sb: Inferred,
    pub typename: Inferred,
    pub composite_type: GraphQLCompositeType,
    pub output_type: GraphQLOutputType,
    pub scalar_type: GraphQLScalarType,
    pub type_expr: TypeExpr,
}

impl DocumentBuilderTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: sdl.as_schema, query: self.schema.query_type, schemas: Schemas::new(self.schema), fragments: Fragments::new(self.schemas), sb: SelectionsBuilder::new(), typename: Introspection::type_name_meta_field_def, composite_type: todo!("derive property at Kotlin line 58"), output_type: todo!("derive property at Kotlin line 59"), scalar_type: todo!("derive property at Kotlin line 60"), type_expr: todo!("derive property at Kotlin line 61") }
    }

    pub fn field(&self, type_: String, field_name: String) -> GraphQLFieldDefinition { if field_name == self.typename.name {
        self.typename;
    } else {
        self.schema.get_field_definition(FieldCoordinates::coordinates(type_, field_name));
    } }

    pub fn key(&self, type_: String, field_name: String, alias: Option<String>, arguments: Argument) -> FieldKey { field(type_, field_name).key(alias, arguments.to_set()) }

    pub fn assert_document(&self, expected: String) {
        let db = DocumentBuilder::new(self.schemas, self.fragments);
        let op = OperationDefinition::new_operation_definition()::operation(OperationDefinition::operation::query)::selection_set(self.sb.build())::build();
        db.add(op);
        let doc = db.build();
        let norm_expected = AstPrinter::print_ast(expected.as_document);
        let actual = AstPrinter::print_ast(doc);
        assert_eq!(norm_expected, actual);
    }
}
