// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/GJSchemaRawErrorTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 16
pub struct GJSchemaRawErrorTest {
    schema: Inferred,
}

impl GJSchemaRawErrorTest {
    pub fn new() -> Self {
        Self { schema: SchemaWithData::new() }
    }

    pub fn accessing_unpopulated_scalar_throws_helpful_error(&self) {
        let def = ScalarTypeDefinition::new_scalar_type_definition()::name("TestScalar".to_owned())::build();
        let scalar = SchemaWithData::Scalar::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 25");
        todo!("translate BinaryExpression at Kotlin line 28");
        todo!("translate BinaryExpression at Kotlin line 29");
    }

    pub fn accessing_unpopulated_enum_throws_helpful_error(&self) {
        let def = EnumTypeDefinition::new_enum_type_definition()::name("TestEnum".to_owned())::build();
        let enum_ = SchemaWithData::Enum::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 37");
        todo!("translate BinaryExpression at Kotlin line 40");
        todo!("translate BinaryExpression at Kotlin line 41");
    }

    pub fn accessing_unpopulated_union_throws_helpful_error(&self) {
        let def = UnionTypeDefinition::new_union_type_definition()::name("TestUnion".to_owned())::build();
        let union = SchemaWithData::Union::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 49");
        todo!("translate BinaryExpression at Kotlin line 52");
        todo!("translate BinaryExpression at Kotlin line 53");
    }

    pub fn accessing_unpopulated_interface_throws_helpful_error(&self) {
        let def = InterfaceTypeDefinition::new_interface_type_definition()::name("TestInterface".to_owned())::build();
        let iface = SchemaWithData::Interface::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 61");
        todo!("translate BinaryExpression at Kotlin line 64");
        todo!("translate BinaryExpression at Kotlin line 65");
    }

    pub fn accessing_unpopulated_object_throws_helpful_error(&self) {
        let def = ObjectTypeDefinition::new_object_type_definition()::name("TestObject".to_owned())::build();
        let obj = SchemaWithData::Object::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 73");
        todo!("translate BinaryExpression at Kotlin line 76");
        todo!("translate BinaryExpression at Kotlin line 77");
    }

    pub fn accessing_unpopulated_input_throws_helpful_error(&self) {
        let def = InputObjectTypeDefinition::new_input_object_definition()::name("TestInput".to_owned())::build();
        let input = SchemaWithData::Input::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let exception = todo!("translate CallExpression at Kotlin line 85");
        todo!("translate BinaryExpression at Kotlin line 88");
        todo!("translate BinaryExpression at Kotlin line 89");
    }

    pub fn calling_populate_twice_on_scalar_throws_helpful_error(&self) {
        let def = ScalarTypeDefinition::new_scalar_type_definition()::name("TestScalar".to_owned())::build();
        let scalar = SchemaWithData::Scalar::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension::of(scalar, todo!("translate LambdaExpression at Kotlin line 100"), true, vec![], None);
        scalar.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 111");
        todo!("translate BinaryExpression at Kotlin line 112");
    }

    pub fn calling_populate_twice_on_enum_throws_helpful_error(&self) {
        let def = EnumTypeDefinition::new_enum_type_definition()::name("TestEnum".to_owned())::build();
        let enum_ = SchemaWithData::Enum::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension::of(enum_, todo!("translate LambdaExpression at Kotlin line 123"), true, vec![], None);
        enum_.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 131");
        todo!("translate BinaryExpression at Kotlin line 134");
        todo!("translate BinaryExpression at Kotlin line 135");
    }

    pub fn calling_populate_twice_on_union_throws_helpful_error(&self) {
        let def = UnionTypeDefinition::new_union_type_definition()::name("TestUnion".to_owned())::build();
        let union = SchemaWithData::Union::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension::of(union, todo!("translate LambdaExpression at Kotlin line 146"), true, vec![], None);
        union.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 154");
        todo!("translate BinaryExpression at Kotlin line 157");
        todo!("translate BinaryExpression at Kotlin line 158");
    }

    pub fn calling_populate_twice_on_interface_throws_helpful_error(&self) {
        let def = InterfaceTypeDefinition::new_interface_type_definition()::name("TestInterface".to_owned())::build();
        let iface = SchemaWithData::Interface::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension_with_supers::of(iface, todo!("translate LambdaExpression at Kotlin line 169"), true, vec![], None, vec![]);
        iface.populate(vec![ext], HashSet::new());
        let exception = todo!("translate CallExpression at Kotlin line 178");
        todo!("translate BinaryExpression at Kotlin line 181");
        todo!("translate BinaryExpression at Kotlin line 182");
    }

    pub fn calling_populate_twice_on_object_throws_helpful_error(&self) {
        let def = ObjectTypeDefinition::new_object_type_definition()::name("TestObject".to_owned())::build();
        let obj = SchemaWithData::Object::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 193"), true, vec![], None, vec![]);
        obj.populate(vec![ext], vec![]);
        let exception = todo!("translate CallExpression at Kotlin line 202");
        todo!("translate BinaryExpression at Kotlin line 205");
        todo!("translate BinaryExpression at Kotlin line 206");
    }

    pub fn calling_populate_twice_on_input_throws_helpful_error(&self) {
        let def = InputObjectTypeDefinition::new_input_object_definition()::name("TestInput".to_owned())::build();
        let input = SchemaWithData::Input::new(self.schema, def.name, HMap::singleton(TypeDefData::new(def, vec![])));
        let ext = ViaductSchema::extension::of(input, todo!("translate LambdaExpression at Kotlin line 217"), true, vec![], None);
        input.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 225");
        todo!("translate BinaryExpression at Kotlin line 228");
        todo!("translate BinaryExpression at Kotlin line 229");
    }
}
