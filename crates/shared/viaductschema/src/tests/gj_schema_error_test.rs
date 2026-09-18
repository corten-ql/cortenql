// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaErrorTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 17
pub struct GJSchemaErrorTest {
    schema: Inferred,
}

impl GJSchemaErrorTest {
    pub fn new() -> Self {
        Self { schema: SchemaWithData::new() }
    }

    pub fn accessing_unpopulated_scalar_throws_helpful_error(&self) {
        let def = GraphQLScalarType::new_scalar()::name("TestScalar".to_owned())::coercing(Scalars::graph_ql_string::coercing)::build();
        let scalar = SchemaWithData::Scalar::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 26");
        todo!("translate BinaryExpression at Kotlin line 29");
        todo!("translate BinaryExpression at Kotlin line 30");
    }

    pub fn accessing_unpopulated_enum_throws_helpful_error(&self) {
        let def = GraphQLEnumType::new_enum()::name("TestEnum".to_owned())::build();
        let enum_ = SchemaWithData::Enum::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 38");
        todo!("translate BinaryExpression at Kotlin line 41");
        todo!("translate BinaryExpression at Kotlin line 42");
    }

    pub fn accessing_unpopulated_union_throws_helpful_error(&self) {
        let member_type = GraphQLObjectType::new_object()::name("Member".to_owned())::build();
        let def = GraphQLUnionType::new_union_type()::name("TestUnion".to_owned())::possible_type(member_type)::build();
        let union = SchemaWithData::Union::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 52");
        todo!("translate BinaryExpression at Kotlin line 55");
        todo!("translate BinaryExpression at Kotlin line 56");
    }

    pub fn accessing_unpopulated_interface_throws_helpful_error(&self) {
        let def = GraphQLInterfaceType::new_interface()::name("TestInterface".to_owned())::build();
        let iface = SchemaWithData::Interface::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 64");
        todo!("translate BinaryExpression at Kotlin line 67");
        todo!("translate BinaryExpression at Kotlin line 68");
    }

    pub fn accessing_unpopulated_object_throws_helpful_error(&self) {
        let def = GraphQLObjectType::new_object()::name("TestObject".to_owned())::build();
        let obj = SchemaWithData::Object::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 79");
        todo!("translate BinaryExpression at Kotlin line 80");
    }

    pub fn accessing_unpopulated_input_throws_helpful_error(&self) {
        let def = GraphQLInputObjectType::new_input_object()::name("TestInput".to_owned())::build();
        let input = SchemaWithData::Input::new(self.schema, def.name, HMap::singleton(def));
        let exception = todo!("translate CallExpression at Kotlin line 88");
        todo!("translate BinaryExpression at Kotlin line 91");
        todo!("translate BinaryExpression at Kotlin line 92");
    }

    pub fn calling_populate_twice_on_scalar_throws_helpful_error(&self) {
        let def = GraphQLScalarType::new_scalar()::name("TestScalar".to_owned())::coercing(Scalars::graph_ql_string::coercing)::build();
        let scalar = SchemaWithData::Scalar::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension::of(scalar, todo!("translate LambdaExpression at Kotlin line 103"), true, vec![], None)];
        scalar.populate(extensions);
        let exception = todo!("translate CallExpression at Kotlin line 114");
        todo!("translate BinaryExpression at Kotlin line 117");
        todo!("translate BinaryExpression at Kotlin line 118");
    }

    pub fn calling_populate_twice_on_enum_throws_helpful_error(&self) {
        let def = GraphQLEnumType::new_enum()::name("TestEnum".to_owned())::build();
        let enum_ = SchemaWithData::Enum::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension::of(enum_, todo!("translate LambdaExpression at Kotlin line 129"), true, vec![], None)];
        enum_.populate(extensions);
        let exception = todo!("translate CallExpression at Kotlin line 140");
        todo!("translate BinaryExpression at Kotlin line 143");
        todo!("translate BinaryExpression at Kotlin line 144");
    }

    pub fn calling_populate_twice_on_union_throws_helpful_error(&self) {
        let member_type = GraphQLObjectType::new_object()::name("Member".to_owned())::build();
        let def = GraphQLUnionType::new_union_type()::name("TestUnion".to_owned())::possible_type(member_type)::build();
        let union = SchemaWithData::Union::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension::of(union, todo!("translate LambdaExpression at Kotlin line 157"), true, vec![], None)];
        union.populate(extensions);
        let exception = todo!("translate CallExpression at Kotlin line 168");
        todo!("translate BinaryExpression at Kotlin line 171");
        todo!("translate BinaryExpression at Kotlin line 172");
    }

    pub fn calling_populate_twice_on_interface_throws_helpful_error(&self) {
        let def = GraphQLInterfaceType::new_interface()::name("TestInterface".to_owned())::build();
        let iface = SchemaWithData::Interface::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension_with_supers::of(iface, todo!("translate LambdaExpression at Kotlin line 183"), true, vec![], None, vec![])];
        iface.populate(extensions, HashSet::new());
        let exception = todo!("translate CallExpression at Kotlin line 195");
        todo!("translate BinaryExpression at Kotlin line 198");
        todo!("translate BinaryExpression at Kotlin line 199");
    }

    pub fn calling_populate_twice_on_object_throws_helpful_error(&self) {
        let def = GraphQLObjectType::new_object()::name("TestObject".to_owned())::build();
        let obj = SchemaWithData::Object::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 210"), true, vec![], None, vec![])];
        obj.populate(extensions, vec![]);
        let exception = todo!("translate CallExpression at Kotlin line 222");
        todo!("translate BinaryExpression at Kotlin line 225");
        todo!("translate BinaryExpression at Kotlin line 226");
    }

    pub fn calling_populate_twice_on_input_throws_helpful_error(&self) {
        let def = GraphQLInputObjectType::new_input_object()::name("TestInput".to_owned())::build();
        let input = SchemaWithData::Input::new(self.schema, def.name, HMap::singleton(def));
        let extensions = vec![ViaductSchema::extension::of(input, todo!("translate LambdaExpression at Kotlin line 237"), true, vec![], None)];
        input.populate(extensions);
        let exception = todo!("translate CallExpression at Kotlin line 248");
        todo!("translate BinaryExpression at Kotlin line 251");
        todo!("translate BinaryExpression at Kotlin line 252");
    }
}
