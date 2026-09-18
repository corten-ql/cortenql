// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial05/SimpleMutationsFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 15
pub struct SimpleMutationsFeatureAppTest {

}

impl SimpleMutationsFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn clean_up(&self) {
        users.clear();
        next_id.set(1);
    }

    pub fn creates_a_new_user_and_demonstrates_id_extraction(&self) {
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 193").trim_indent());
        let created_user_id = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 208");
        result.todo!("translate CallExpression at Kotlin line 212");
        let global_id = get_internal_id(created_user_id);
        execute(todo!("translate StringTemplateExpression at Kotlin line 225").trim_indent()).todo!("translate CallExpression at Kotlin line 233");
    }

    pub fn updates_existing_user_with_proper_id_handling(&self) {
        let create_result = execute(todo!("translate StringTemplateExpression at Kotlin line 247").trim_indent());
        let created_user_id = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 259");
        let global_id = get_internal_id(created_user_id);
        execute(todo!("translate StringTemplateExpression at Kotlin line 267").trim_indent()).todo!("translate CallExpression at Kotlin line 279");
    }

    pub fn demonstrates_complete_crud_flow(&self) {
        let create_result = execute(todo!("translate StringTemplateExpression at Kotlin line 294").trim_indent());
        let created_user_id = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 306");
        let global_id = get_internal_id(created_user_id);
        execute(todo!("translate StringTemplateExpression at Kotlin line 314").trim_indent()).todo!("translate CallExpression at Kotlin line 323");
    }
}

pub struct SimpleMutationsFeatureAppTest_Companion {
    users: Inferred,
    next_id: Inferred,
}

impl SimpleMutationsFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { users: ConcurrentHashMap::new(), next_id: AtomicInteger::new(1) }
    }
}

pub struct SimpleMutationsFeatureAppTest_UserNodeResolver {

}

impl SimpleMutationsFeatureAppTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let internal_id = ctx.id.internal_id;
        todo!("translate DestructuringDeclaration at Kotlin line 95");
        return User::Builder::new(ctx)::id(ctx.id)::name(name)::email(email)::build();
    }
}

pub struct SimpleMutationsFeatureAppTest_userResolver {

}

impl SimpleMutationsFeatureAppTest_userResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<User> {
        return todo!("translate TryExpression at Kotlin line 112");
    }
}

pub struct SimpleMutationsFeatureAppTest_CreateUserResolver {

}

impl SimpleMutationsFeatureAppTest_CreateUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let input = ctx.arguments.input;
        let new_id = todo!("translate StringTemplateExpression at Kotlin line 143");
        users[new_id] = Pair::new(input.name, input.email);
        return User::Builder::new(ctx)::id(ctx.global_id_for(User::reflection, new_id))::name(input.name)::email(input.email)::build();
    }
}

pub struct SimpleMutationsFeatureAppTest_UpdateUserResolver {

}

impl SimpleMutationsFeatureAppTest_UpdateUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<User> {
        let input = ctx.arguments.input;
        let id = ctx.arguments.id;
        let updated = users.todo!("translate CallExpression at Kotlin line 174");
        return if updated != None {
            User::Builder::new(ctx)::id(ctx.global_id_for(User::reflection, id))::name(input.name)::email(input.email)::build();
        } else {
            None;
        };
    }
}
