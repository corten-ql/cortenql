// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/DomainTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::arb_ext::flatten;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::arb_ir::object_ir;

// Kotlin line 19
pub struct DomainTest {
    cfg: Inferred,
    arb_schema: Inferred,
}

impl DomainTest {
    pub fn new() -> Self {
        Self { cfg: Config::default + (todo!("translate BinaryExpression at Kotlin line 20")), arb_schema: Arb::viaduct_schema(self.cfg) }
    }

    pub fn map_identity(&self) { todo!("translate CallExpression at Kotlin line 25") }

    pub fn map_simple(&self) {
        let mapper = TestDomain1::mapper_to(TestDomain2);
        let obj1 = TestDomain1::value::Object::new("Foo".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 49"), todo!("translate BinaryExpression at Kotlin line 50")));
        let obj2 = mapper(obj1);
        assert_eq!(TestDomain2::value::Object::new("foo".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 65"))), obj2);
        let obj3 = mapper_inverse(obj2);
        assert_eq!(obj1, obj3);
    }
}

// Kotlin line 81
pub struct TestDomain1 {
    pub conv: Conv<Object, Object>,
}

impl TestDomain1 {
    pub fn new() -> Self {
        Self { conv: Conv::new(todo!("translate CallableReferenceExpression at Kotlin line 109"), todo!("translate CallableReferenceExpression at Kotlin line 109")) }
    }

    fn to_ir_object(&self, obj: Object) -> Object {
        let new_name = obj.name.lowercase();
        let new_fields = obj.fields.todo!("translate CallExpression at Kotlin line 114");
        return IR::value::Object::new(new_name, new_fields);
    }

    fn to_ir(&self, value: Value) -> Value { todo!("translate WhenExpression at Kotlin line 119") }

    fn from_ir_object(&self, ir: Object) -> Object {
        let new_name = ir.name.todo!("translate CallExpression at Kotlin line 127");
        let new_fields = ir.fields.todo!("translate CallExpression at Kotlin line 128");
        return Value::Object::new(new_name, new_fields);
    }

    fn from_ir(&self, field_name: String, ir: Value) -> Value { todo!("translate WhenExpression at Kotlin line 137") }
}

pub trait TestDomain1_Value {

}

pub struct TestDomain1_Value_Char {
    pub value: Char,
}

impl TestDomain1_Value_Char {
    pub fn new(value: Char) -> Self {
        Self { value }
    }
}

pub struct TestDomain1_Value_Int {
    pub value: Int,
}

impl TestDomain1_Value_Int {
    pub fn new(value: Int) -> Self {
        Self { value }
    }
}

pub struct TestDomain1_Value_Str {
    pub value: String,
}

impl TestDomain1_Value_Str {
    pub fn new(value: String) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestDomain1_Value_Object {
    pub name: String,
    pub fields: HashMap<String, Value>,
}

impl TestDomain1_Value_Object {
    pub fn new(name: String, fields: HashMap<String, Value>) -> Self {
        Self { name, fields }
    }
}

// Kotlin line 152
pub struct TestDomain2 {
    value_conv: Inferred,
    pub conv: Conv<Object, Object>,
}

impl TestDomain2 {
    pub fn new() -> Self {
        Self { value_conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 165"), todo!("translate LambdaExpression at Kotlin line 171")), conv: Conv::new(todo!("translate LambdaExpression at Kotlin line 181"), todo!("translate LambdaExpression at Kotlin line 184")) }
    }
}

pub trait TestDomain2_Value {

}

pub struct TestDomain2_Value_Int {
    pub value: Int,
}

impl TestDomain2_Value_Int {
    pub fn new(value: Int) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TestDomain2_Value_Object {
    pub name: String,
    pub fields: HashMap<String, Value>,
}

impl TestDomain2_Value_Object {
    pub fn new(name: String, fields: HashMap<String, Value>) -> Self {
        Self { name, fields }
    }
}
