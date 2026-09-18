// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/idof/KotlinIdOfContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 12
pub trait KotlinIdOfContractTest {

}

pub struct KotlinIdOfContractTest_UserNodeResolver {

}

impl KotlinIdOfContractTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let id = ctx.id;
        let id_list = vec![];
        let id_map = HashMap::new();
        ctx.ref_(id);
        User::Builder::new(ctx)::id(id);
        User::Builder::new(ctx)::cohost_id(id);
        Query_UserFromArgument_Arguments::Builder::new(ctx)::id(id);
        HostID::Builder::new(ctx)::id(id);
        id_list.add(id);
        id_map[id] = None;
        local_consumption(ctx, id);
        local_supertype_consumption(id, id_list, id_map);
        local_supertype_consumption(id, vec![id], map_of(todo!("translate BinaryExpression at Kotlin line 82")));
        let alice = ctx.global_id_for(User::reflection, "alice@yahoo.com".to_owned());
        ctx.ref_(alice);
        User::Builder::new(ctx)::id(alice);
        User::Builder::new(ctx)::cohost_id(alice);
        Query_UserFromArgument_Arguments::Builder::new(ctx)::id(alice);
        HostID::Builder::new(ctx)::id(alice);
        id_list.add(alice);
        id_map[alice] = None;
        local_consumption(ctx, alice);
        local_supertype_consumption(alice, id_list, id_map);
        local_supertype_consumption(alice, vec![alice], map_of(todo!("translate BinaryExpression at Kotlin line 95")));
        let bob = ctx.global_id_for(User::reflection, "bob@hotmail.com".to_owned());
        return todo!("translate WhenExpression at Kotlin line 99");
    }

    pub fn local_consumption(&self, ctx: Context, id: GlobalID<User>) {
        User::Builder::new(ctx)::id(id);
        User::Builder::new(ctx)::cohost_id(id);
        Query_UserFromArgument_Arguments::Builder::new(ctx)::id(id);
        HostID::Builder::new(ctx)::id(id);
    }

    pub fn local_supertype_consumption(&self, id: GlobalID<Entity>, ids: Vec<GlobalID<Node>>, id_map: HashMap<GlobalID<Entity>, Option<KotlinAny>>) -> Vec<GlobalID<Node>> {
        return ids + vec![id] + id_map.keys.todo!("translate CallExpression at Kotlin line 121");
    }
}

pub struct KotlinIdOfContractTest_User_CohostResolver {

}

impl KotlinIdOfContractTest_User_CohostResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return ctx.ref_(todo!("translate PostfixExpression at Kotlin line 131"));
    }
}

pub struct KotlinIdOfContractTest_Query_UserFromInputResolver {

}

impl KotlinIdOfContractTest_Query_UserFromInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return ctx.ref_(todo!("translate PostfixExpression at Kotlin line 141").id);
    }
}

pub struct KotlinIdOfContractTest_Query_UserFromArgumentResolver {

}

impl KotlinIdOfContractTest_Query_UserFromArgumentResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return User::Builder::new(ctx)::id(ctx.arguments.id)::name("Alice".to_owned())::build();
    }
}

pub struct KotlinIdOfContractTest_Query_EntityFromIDResolver {

}

impl KotlinIdOfContractTest_Query_EntityFromIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Entity {
        let id = ctx.arguments.id;
        if !id.type_.kcls.is_subclass_of(Entity::reflection::kcls) { todo!("map exception to Result at Kotlin line 165") };
        if id.type_ != User::reflection { todo!("map exception to Result at Kotlin line 166") };
        todo!("translate AnnotatedExpression at Kotlin line 167");
    }
}

pub struct KotlinIdOfContractTest_Query_UserIDResolver {

}

impl KotlinIdOfContractTest_Query_UserIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> GlobalID<User> { ctx.global_id_for(User::reflection, "alice@yahoo.com".to_owned()) }
}

pub struct KotlinIdOfContractTest_Query_UserIDsResolver {

}

impl KotlinIdOfContractTest_Query_UserIDsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Option<GlobalID<User>>> { vec![ctx.global_id_for(User::reflection, "alice@yahoo.com".to_owned()), None, ctx.global_id_for(User::reflection, "bob@hotmail.com".to_owned())] }
}

pub struct KotlinIdOfContractTest_Query_NullableUserIDResolver {

}

impl KotlinIdOfContractTest_Query_NullableUserIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<GlobalID<User>> { None }
}

pub struct KotlinIdOfContractTest_Query_PlainIDResolver {

}

impl KotlinIdOfContractTest_Query_PlainIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "plain-id".to_owned() }
}
