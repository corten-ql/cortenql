// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/noderesolver/KotlinNodeResolverContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 12
pub struct KotlinNodeResolverContractTest {

}

impl KotlinNodeResolverContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn node_resolver_may_not_return_a_node_reference(&self) {
        NodeObjResolver::should_return_node_reference = true;
        todo!("translate TryExpression at Kotlin line 66");
    }
}

pub struct KotlinNodeResolverContractTest_QueryNodeObjResolver {

}

impl KotlinNodeResolverContractTest_QueryNodeObjResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> NodeObj {
        return NodeObj::Builder::new(ctx)::id(ctx.global_id_for(NodeObj::reflection, ctx.arguments.id))::value(ctx.arguments.id)::build();
    }
}

pub struct KotlinNodeResolverContractTest_NodeReferenceResolver {

}

impl KotlinNodeResolverContractTest_NodeReferenceResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> NodeObj {
        return ctx.ref_(ctx.global_id_for(NodeObj::reflection, ctx.arguments.id));
    }
}

pub struct KotlinNodeResolverContractTest_ObjectWithNodeFieldResolver {

}

impl KotlinNodeResolverContractTest_ObjectWithNodeFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<ObjectWithNodeField> {
        return ObjectWithNodeField::Builder::new(ctx)::node(ctx.ref_(ctx.global_id_for(NodeObj::reflection, "nestedNode".to_owned())))::build();
    }
}

pub struct KotlinNodeResolverContractTest_NodeObjResolver {

}

impl KotlinNodeResolverContractTest_NodeObjResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> NodeObj {
        if should_return_node_reference {
            return ctx.ref_(ctx.global_id_for(NodeObj::reflection, "tenant1".to_owned()));
        };
        return NodeObj::Builder::new(ctx)::value("foo".to_owned())::build();
    }
}

pub struct KotlinNodeResolverContractTest_NodeObjResolver_Companion {
    pub should_return_node_reference: bool,
}

impl KotlinNodeResolverContractTest_NodeObjResolver_Companion {
    pub fn new() -> Self {
        Self { should_return_node_reference: false }
    }
}

pub struct KotlinNodeResolverContractTest_NodeRefWithIllegalAccessResolver {

}

impl KotlinNodeResolverContractTest_NodeRefWithIllegalAccessResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> NodeObj {
        let ref_ = ctx.ref_(ctx.global_id_for(NodeObj::reflection, "1".to_owned()));
        ref_.get_id_or_throw();
        ref_.get_value_or_throw();
        return ref_;
    }
}
