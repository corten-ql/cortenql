// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/GraphQLTypeRelationsTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 13
pub struct GraphQLTypeRelationsTest {

}

impl GraphQLTypeRelationsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn identity(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 94").trim_indent());
        vec!["Object".to_owned(), "Union".to_owned(), "Interface".to_owned()].todo!("translate CallExpression at Kotlin line 100");
    }

    pub fn is_spreadable_union_member(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 114").trim_indent());
        f.assert_mutually_spreadable("Object".to_owned(), "Union".to_owned());
    }

    pub fn is_spreadable_interface_impl(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 126").trim_indent());
        f.assert_mutually_spreadable("Interface".to_owned(), "Impl".to_owned());
    }

    pub fn unrelated_types(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 138").trim_indent());
        let types = vec!["Foo".to_owned(), "Bar".to_owned(), "Interface".to_owned(), "Union".to_owned()];
        types.todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn interface_coparents(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 165").trim_indent());
        let types = set_of("Int1".to_owned(), "Int2".to_owned(), "Int3".to_owned());
        f.assert_spreadable(types, types);
        types.todo!("translate CallExpression at Kotlin line 176");
    }

    pub fn interface_chain(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 192"));
        f.assert_mutually_spreadable("Int1".to_owned(), "Int2".to_owned(), "Int3".to_owned(), "Object".to_owned());
        f.assert_narrowing_sequence("Int1".to_owned(), "Int2".to_owned(), "Int3".to_owned(), "Object".to_owned());
    }

    pub fn is_spreadable_union_coparent_spreadability(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 208").trim_indent());
        f.assert_mutually_spreadable("Object".to_owned(), "Union1".to_owned(), "Union2".to_owned());
        assert_eq!(GraphQLTypeRelation::coparent, f.relation_unwrapped("Union1".to_owned(), "Union2".to_owned()));
    }

    pub fn is_spreadable_union_interface_coparents(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 226").trim_indent());
        f.assert_mutually_spreadable("Object".to_owned(), "Union".to_owned(), "Interface".to_owned());
    }

    pub fn is_spreadable_union_siblings_are_not_spreadable(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 243").trim_indent());
        assert_false(f.is_spreadable("Foo".to_owned(), "Bar".to_owned()));
        assert_false(f.is_spreadable("Bar".to_owned(), "Foo".to_owned()));
    }

    pub fn throws_when_type_is_not_in_schema(&self) {
        let schema = mk_schema(todo!("translate StringTemplateExpression at Kotlin line 258").trim_indent());
        let rels = GraphQLTypeRelations::new(schema);
        let foo = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 266");
        let other = GraphQLObjectType::new_object()::name("Other".to_owned())::build();
        todo!("translate CallExpression at Kotlin line 269");
        todo!("translate CallExpression at Kotlin line 273");
        todo!("translate CallExpression at Kotlin line 277");
        todo!("translate CallExpression at Kotlin line 281");
    }

    pub fn union_members(&self) {
        let f = Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 290").trim_indent());
        f.assert_narrowing_sequence("FooOrBar".to_owned(), "Foo".to_owned());
        f.assert_narrowing_sequence("FooOrBar".to_owned(), "Bar".to_owned());
        f.assert_mutually_spreadable("Foo".to_owned(), "FooOrBar".to_owned(), "Interface".to_owned());
        f.assert_mutually_spreadable("Bar".to_owned(), "FooOrBar".to_owned(), "Interface".to_owned());
        assert_false(f.is_spreadable("Foo".to_owned(), "Bar".to_owned()));
    }

    pub fn possible_object_types_interfaces(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 314").trim_indent())::todo!("translate CallExpression at Kotlin line 320");
    }

    pub fn possible_object_types_object(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 329").trim_indent())::todo!("translate CallExpression at Kotlin line 337");
    }

    pub fn possible_object_types_union(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 346").trim_indent())::todo!("translate CallExpression at Kotlin line 352");
    }

    pub fn abstract_abstract_interfaces_without_concrete_impl(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 360").trim_indent())::todo!("translate CallExpression at Kotlin line 364");
    }

    pub fn union_ignores_viaduct_ignore_members(&self) {
        Fixture::new(todo!("translate StringTemplateExpression at Kotlin line 377").trim_indent())::todo!("translate CallExpression at Kotlin line 381");
    }
}

pub struct GraphQLTypeRelationsTest_Fixture {
    pub sdl: String,
    pub schema: GraphQLSchema,
    pub rels: GraphQLTypeRelations,
    pub as_composite_type: GraphQLCompositeType,
}

impl GraphQLTypeRelationsTest_Fixture {
    pub fn new(sdl: String) -> Self {
        Self { sdl, schema: todo!("derive property at Kotlin line 17"), rels: todo!("derive property at Kotlin line 18"), as_composite_type: todo!("derive property at Kotlin line 20") }
    }

    pub fn is_spreadable(&self, a: String, b: String) -> bool {
        let aa = a.as_composite_type;
        let bb = b.as_composite_type;
        let is_spreadable = self.rels.is_spreadable(aa, bb);
        let in_spreadable_types = self.rels.spreadable_types(aa).contains(bb);
        return is_spreadable && in_spreadable_types;
    }

    pub fn relation_unwrapped(&self, a: String, b: String) -> Relation { self.rels.relation_unwrapped(a.as_composite_type, b.as_composite_type) }

    pub fn assert_spreadable(&self, a: String, b: String) -> Inferred { assert_spreadable(set_of(a), set_of(b)) }

    pub fn assert_spreadable(&self, parent_types: HashSet<String>, fragment_types: HashSet<String>) {
        parent_types.todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn assert_narrowing_sequence(&self, types: String) {
        types.indices.todo!("translate CallExpression at Kotlin line 66");
    }

    pub fn assert_mutually_spreadable(&self, types: String) -> Inferred { assert_spreadable(types.to_set(), types.to_set()) }

    pub fn assert_possible_object_types(&self, type_: String, possible_obj_types: String) {
        let actual = self.rels.possible_object_types(type_.as_composite_type).to_list().todo!("translate CallExpression at Kotlin line 85");
        assert_eq!(possible_obj_types.to_set(), actual.to_set());
    }
}

// Kotlin line 389
pub fn mk_schema(sdl: String) -> GraphQLSchema {
    let tdr = SchemaParser::new()::parse(sdl);
    return SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
}
