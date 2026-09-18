// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/mocks/Mocks.kt
use std::collections::{HashMap, HashSet};
use crate::reflection_loader::ReflectionLoader;
use crate::type_::Type;
use crate::grt::GRT;
use crate::node_object::NodeCompositeOutput;
use crate::node_object::NodeObject;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 19
pub fn create_schema(sdl: String) -> GraphQLSchema {
    let tdr = SchemaParser::new()::parse(sdl);
    return SchemaGenerator::new()::make_executable_schema(tdr, RuntimeWiring::mocked_wiring);
}

// Kotlin line 29
pub fn mock_reflection_loader(package_name: String, class_loader: ClassLoader) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 40") }

// Kotlin line 50
pub fn viaduct() -> ViaductSchema { todo!("property initialization at Kotlin line 50") }

// Kotlin line 55
pub struct MockType<T> {
    pub name: String,
    pub kcls: KClass<T>,
}

impl<T> MockType<T> {
    pub fn new(name: String, kcls: KClass<T>) -> Self {
        Self { name, kcls }
    }
}

pub struct MockType_Companion {

}

impl MockType_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn mk_node_object(&self, name: String) -> Type<NodeObject> { MockType::new(name, todo!("translate ClassLiteralExpression at Kotlin line 61")) }
}

// Kotlin line 65
pub struct MockReflectionLoaderImpl {
    pub types: Type<KotlinAny>,
    map: HashMap<String, Type<KotlinAny>>,
}

impl MockReflectionLoaderImpl {
    pub fn new(types: Type<KotlinAny>) -> Self {
        Self { types, map: types.todo!("translate CallExpression at Kotlin line 72") }
    }

    pub fn reflection_for(&self, name: String) -> Type<KotlinAny> {
        return self.map[name].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 75"));
    }

    pub fn get_grtk_class_for(&self, name: String) -> KClass<KotlinAny> {
        return reflection_for(name).kcls;
    }
}

// Kotlin line 83
pub fn test_global_id<T>(receiver: Type<T>, internal_id: String) -> String { GlobalIDCodecDefault::serialize(self.name, internal_id) }

// Kotlin line 94
pub struct MockReflectionLoader {
    pub types: Type<KotlinAny>,
}

impl MockReflectionLoader {
    pub fn new(types: Type<KotlinAny>) -> Self {
        Self { types }
    }

    pub fn reflection_for(&self, name: String) -> Type<KotlinAny> { self.types.todo!("translate CallExpression at Kotlin line 101").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 101")) }

    pub fn get_grtk_class_for(&self, name: String) -> KClass<KotlinAny> {
        return reflection_for(name).kcls;
    }
}
