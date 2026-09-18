// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/PopulateOnceTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 10
pub struct PopulateOnceTest {
    schema: Inferred,
}

impl PopulateOnceTest {
    pub fn new() -> Self {
        Self { schema: SchemaWithData::new() }
    }

    pub fn accessing_unpopulated_directive_throws_helpful_error(&self) {
        let directive = SchemaWithData::Directive::new(self.schema, "TestDirective".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 28");
        todo!("translate BinaryExpression at Kotlin line 31");
        todo!("translate BinaryExpression at Kotlin line 32");
    }

    pub fn accessing_unpopulated_scalar_throws_helpful_error(&self) {
        let scalar = SchemaWithData::Scalar::new(self.schema, "TestScalar".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 39");
        todo!("translate BinaryExpression at Kotlin line 42");
        todo!("translate BinaryExpression at Kotlin line 43");
    }

    pub fn accessing_unpopulated_scalar_source_location_throws_helpful_error(&self) {
        let scalar = SchemaWithData::Scalar::new(self.schema, "TestScalar".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 50");
        todo!("translate BinaryExpression at Kotlin line 53");
        todo!("translate BinaryExpression at Kotlin line 54");
    }

    pub fn accessing_unpopulated_enum_throws_helpful_error(&self) {
        let enum_type = SchemaWithData::Enum::new(self.schema, "TestEnum".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 61");
        todo!("translate BinaryExpression at Kotlin line 64");
        todo!("translate BinaryExpression at Kotlin line 65");
    }

    pub fn accessing_unpopulated_union_throws_helpful_error(&self) {
        let union = SchemaWithData::Union::new(self.schema, "TestUnion".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 72");
        todo!("translate BinaryExpression at Kotlin line 75");
        todo!("translate BinaryExpression at Kotlin line 76");
    }

    pub fn accessing_unpopulated_interface_throws_helpful_error(&self) {
        let iface = SchemaWithData::Interface::new(self.schema, "TestInterface".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 83");
        todo!("translate BinaryExpression at Kotlin line 86");
        todo!("translate BinaryExpression at Kotlin line 87");
    }

    pub fn accessing_unpopulated_input_throws_helpful_error(&self) {
        let input = SchemaWithData::Input::new(self.schema, "TestInput".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 94");
        todo!("translate BinaryExpression at Kotlin line 97");
        todo!("translate BinaryExpression at Kotlin line 98");
    }

    pub fn accessing_unpopulated_object_throws_helpful_error(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "TestObject".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 105");
        todo!("translate BinaryExpression at Kotlin line 108");
        todo!("translate BinaryExpression at Kotlin line 109");
    }

    pub fn calling_populate_twice_on_directive_throws_helpful_error(&self) {
        let directive = SchemaWithData::Directive::new(self.schema, "TestDirective".to_owned());
        directive.populate(false, HashSet::new(), None, vec![]);
        let exception = todo!("translate CallExpression at Kotlin line 129");
        todo!("translate BinaryExpression at Kotlin line 137");
        todo!("translate BinaryExpression at Kotlin line 138");
    }

    pub fn calling_populate_twice_on_scalar_throws_helpful_error(&self) {
        let scalar = SchemaWithData::Scalar::new(self.schema, "TestScalar".to_owned());
        let ext = ViaductSchema::extension::of(scalar, todo!("translate LambdaExpression at Kotlin line 147"), true, vec![], None);
        scalar.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 157");
        todo!("translate BinaryExpression at Kotlin line 160");
        todo!("translate BinaryExpression at Kotlin line 161");
    }

    pub fn calling_populate_twice_on_enum_throws_helpful_error(&self) {
        let enum_type = SchemaWithData::Enum::new(self.schema, "TestEnum".to_owned());
        let ext = ViaductSchema::extension::of(enum_type, todo!("translate LambdaExpression at Kotlin line 171"), true, vec![], None);
        enum_type.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 179");
        todo!("translate BinaryExpression at Kotlin line 182");
        todo!("translate BinaryExpression at Kotlin line 183");
    }

    pub fn calling_populate_twice_on_union_throws_helpful_error(&self) {
        let union = SchemaWithData::Union::new(self.schema, "TestUnion".to_owned());
        let ext = ViaductSchema::extension::of(union, todo!("translate LambdaExpression at Kotlin line 193"), true, vec![], None);
        union.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 201");
        todo!("translate BinaryExpression at Kotlin line 204");
        todo!("translate BinaryExpression at Kotlin line 205");
    }

    pub fn calling_populate_twice_on_interface_throws_helpful_error(&self) {
        let iface = SchemaWithData::Interface::new(self.schema, "TestInterface".to_owned());
        let ext = ViaductSchema::extension_with_supers::of(iface, todo!("translate LambdaExpression at Kotlin line 215"), true, vec![], vec![], None);
        iface.populate(vec![ext], HashSet::new());
        let exception = todo!("translate CallExpression at Kotlin line 224");
        todo!("translate BinaryExpression at Kotlin line 227");
        todo!("translate BinaryExpression at Kotlin line 228");
    }

    pub fn calling_populate_twice_on_input_throws_helpful_error(&self) {
        let input = SchemaWithData::Input::new(self.schema, "TestInput".to_owned());
        let ext = ViaductSchema::extension::of(input, todo!("translate LambdaExpression at Kotlin line 238"), true, vec![], None);
        input.populate(vec![ext]);
        let exception = todo!("translate CallExpression at Kotlin line 246");
        todo!("translate BinaryExpression at Kotlin line 249");
        todo!("translate BinaryExpression at Kotlin line 250");
    }

    pub fn calling_populate_twice_on_object_throws_helpful_error(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "TestObject".to_owned());
        let ext = ViaductSchema::extension_with_supers::of(obj, todo!("translate LambdaExpression at Kotlin line 260"), true, vec![], vec![], None);
        obj.populate(vec![ext], vec![]);
        let exception = todo!("translate CallExpression at Kotlin line 269");
        todo!("translate BinaryExpression at Kotlin line 272");
        todo!("translate BinaryExpression at Kotlin line 273");
    }

    pub fn object_possible_object_types_is_not_empty_when_cast_to_type_def_impl(&self) {
        let obj = SchemaWithData::Object::new(self.schema, "TestObject".to_owned());
        obj.possible_object_types.should_not_be_empty();
        let as_type_def: TypeDef = obj;
        as_type_def.possible_object_types.should_not_be_empty();
    }
}
