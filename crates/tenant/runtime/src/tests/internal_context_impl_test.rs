// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/internal/InternalContextImplTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::default_grt_conv_factory::DefaultGRTConvFactory;
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::reflection_loader::ReflectionLoader;
use vd_tenant_api::internal_context::internal;
use vd_tenant_api::tests::mocks::MockReflectionLoader;
use vd_tenant_api::tests::mocks::MockType;
use vd_tenant_api::tests::mocks::test_global_id;
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeCompositeOutput;
use vd_tenant_api::node_object::NodeObject;
use vd_tenant_api::object::Object;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mocks::MockSchema;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec::GlobalIDCodec;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 28
pub struct InternalContextImplTest {
    schema: Inferred,
}

impl InternalContextImplTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::minimal }
    }

    pub fn simple(&self) {
        let ctx = InternalContextImpl::new(self.schema, GlobalIDCodecDefault, MockReflectionLoader::new(), DefaultGRTConvFactory);
        assert_same(self.schema, ctx.schema);
    }

    pub fn execution_context_internal(&self) {
        let ec = TestCompositeContext::new();
        assert_same(ec, ec.internal);
    }

    pub fn execution_context_internal_not_an_internal_context(&self) {
        let ec = TestExecutionContext::new();
        todo!("translate CallExpression at Kotlin line 46");
    }

    pub fn deserialize_global_id_reconstructs_global_id_with_proper_type(&self) {
        let type_ = MockType::mk_node_object("TestType".to_owned());
        let ctx = InternalContextImpl::new(self.schema, GlobalIDCodecDefault, MockReflectionLoader::new(type_), DefaultGRTConvFactory);
        let serialized = type_.test_global_id("internal-123".to_owned());
        let deserialized = ctx.deserialize_global_id(serialized);
        assert_eq!("TestType".to_owned(), deserialized.type_.name);
        assert_eq!("internal-123".to_owned(), deserialized.internal_id);
    }

    pub fn deserialize_global_id_with_different_internal_i_ds(&self) {
        let type_ = MockType::mk_node_object("Product".to_owned());
        let ctx = InternalContextImpl::new(self.schema, GlobalIDCodecDefault, MockReflectionLoader::new(type_), DefaultGRTConvFactory);
        let id1 = ctx.deserialize_global_id(type_.test_global_id("abc".to_owned()));
        let id2 = ctx.deserialize_global_id(type_.test_global_id("xyz".to_owned()));
        assert_eq!("abc".to_owned(), id1.internal_id);
        assert_eq!("xyz".to_owned(), id2.internal_id);
        assert_eq!(id1.type_.name, id2.type_.name);
    }

    pub fn deserialize_global_id_throws_for_non_node_object_type(&self) {
        let non_node_type = MockType::new("NonNodeType".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 78"));
        let ctx = InternalContextImpl::new(self.schema, GlobalIDCodecDefault, MockReflectionLoader::new(non_node_type), DefaultGRTConvFactory);
        let serialized = GlobalIDCodecDefault::serialize("NonNodeType".to_owned(), "id-123".to_owned());
        let exception = todo!("translate CallExpression at Kotlin line 82");
        assert_eq!(format!("type `NonNodeType` from GlobalID '{}' is not a NodeObject", serialized), exception.message);
    }

    pub fn deserialize_global_id_throws_tenant_usage_exception_for_malformed_global_id(&self) {
        let type_ = MockType::mk_node_object("TestType".to_owned());
        let ctx = InternalContextImpl::new(self.schema, GlobalIDCodecDefault, MockReflectionLoader::new(type_), DefaultGRTConvFactory);
        let exception = todo!("translate CallExpression at Kotlin line 93");
        assert!(todo!("translate SafeQualifiedExpression at Kotlin line 96").unwrap_or_else(|| false));
        assert!(todo!("translate IsExpression at Kotlin line 97"));
    }
}

// Kotlin line 101
pub struct TestExecutionContext {
    pub request_context: Option<KotlinAny>,
}

impl TestExecutionContext {
    pub fn new() -> Self {
        Self { request_context: todo!("derive property at Kotlin line 102") }
    }

    pub fn global_id_for<T>(&self, type_: Type<T>, internal_id: String) -> GlobalID<T> { TODO::new() }
}

// Kotlin line 110
pub struct TestCompositeContext {
    pub schema: EngineSchema,
    pub global_id_codec: GlobalIDCodec,
    pub reflection_loader: ReflectionLoader,
    pub grt_conv_factory: Inferred,
}

impl TestCompositeContext {
    pub fn new() -> Self {
        Self { schema: todo!("derive property at Kotlin line 111"), global_id_codec: todo!("derive property at Kotlin line 112"), reflection_loader: todo!("derive property at Kotlin line 113"), grt_conv_factory: todo!("derive property at Kotlin line 114") }
    }

    pub fn deserialize_global_id<T>(&self, serialized: String) -> GlobalID<T> { TODO::new() }
}
