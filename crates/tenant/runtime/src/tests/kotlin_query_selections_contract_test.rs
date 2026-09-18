// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/queryselections/KotlinQuerySelectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 17
pub struct ViewerAndUserQuery {

}

impl ViewerAndUserQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 20
pub struct UserFieldsQuery {

}

impl UserFieldsQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 23
pub struct UserWithUpperNameQuery {

}

impl UserWithUpperNameQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 26
pub struct KotlinQuerySelectionsContractTest {

}

impl KotlinQuerySelectionsContractTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn query_derived_grt_returns_directly_selected_field(&self) {
        observed_selections.set(None);
        execute("{ copiedUser(id: \"direct\") { id } }".to_owned()).todo!("translate CallExpression at Kotlin line 153");
        assert_selected_fields(set_of("id".to_owned()), observed_selections.get());
    }

    pub fn rss_supplies_name_when_client_selects_only_upper_name(&self) {
        observed_rss_name.set(None);
        execute("{ user(id: \"source\") { upperName } }".to_owned()).todo!("translate CallExpression at Kotlin line 162");
        assert_selected_fields("User-source".to_owned(), observed_rss_name.get());
    }

    pub fn upstream_rss_selections_reach_query_derived_grt_resolver(&self) {
        observed_selections.set(None);
        observed_rss_name.set(None);
        execute("{ upperNameFromRss }".to_owned()).todo!("translate CallExpression at Kotlin line 172");
        assert_selected_fields(set_of("upperName".to_owned()), observed_selections.get());
        assert_selected_fields("User-rss-only".to_owned(), observed_rss_name.get());
    }

    pub fn each_query_derived_grt_receives_selections_for_its_output_position(&self) {
        observed_selections_by_id.clear();
        execute("{ first: copiedUser(id: \"first\") { id } second: copiedUser(id: \"second\") { upperName } }".to_owned()).todo!("translate CallExpression at Kotlin line 182");
        assert_selected_fields(set_of("id".to_owned()), observed_selections_by_id["first".to_owned()]);
        assert_selected_fields(set_of("upperName".to_owned()), observed_selections_by_id["second".to_owned()]);
    }

    pub fn query_derived_grt_resolves_rss_field_selected_without_its_source(&self) {
        observed_selections.set(None);
        execute("{ copiedUser(id: \"rss\") { upperName } }".to_owned()).todo!("translate CallExpression at Kotlin line 195");
        assert_selected_fields(set_of("upperName".to_owned()), observed_selections.get());
    }

    pub fn query_derived_grt_exposes_explicitly_selected_rss_source(&self) {
        observed_selections.set(None);
        execute("{ copiedUser(id: \"explicit\") { name upperName } }".to_owned()).todo!("translate CallExpression at Kotlin line 204");
        assert_selected_fields(set_of("name".to_owned(), "upperName".to_owned()), observed_selections.get());
    }

    pub fn query_derived_grt_resolves_aliased_rss_field_without_selecting_its_source(&self) {
        observed_selections.set(None);
        execute("{ copiedUser(id: \"alias\") { renamed: upperName } }".to_owned()).todo!("translate CallExpression at Kotlin line 218");
        assert_selected_fields(set_of("upperName".to_owned()), observed_selections.get());
    }
}

pub struct KotlinQuerySelectionsContractTest_Companion {
    observed_selections: Inferred,
    observed_rss_name: Inferred,
    observed_selections_by_id: Inferred,
}

impl KotlinQuerySelectionsContractTest_Companion {
    pub fn new() -> Self {
        Self { observed_selections: AtomicReference::new(), observed_rss_name: AtomicReference::new(), observed_selections_by_id: ConcurrentHashMap::new() }
    }
}

pub struct KotlinQuerySelectionsContractTest_Query_ViewerResolver {

}

impl KotlinQuerySelectionsContractTest_Query_ViewerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return User::Builder::new(ctx)::id("viewer-123".to_owned())::name("ViewerUser".to_owned())::build();
    }
}

pub struct KotlinQuerySelectionsContractTest_Query_NullableViewerResolver {

}

impl KotlinQuerySelectionsContractTest_Query_NullableViewerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<User> {
        return None;
    }
}

pub struct KotlinQuerySelectionsContractTest_Query_UserResolver {

}

impl KotlinQuerySelectionsContractTest_Query_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let user_id = ctx.arguments.id;
        return User::Builder::new(ctx)::id(user_id)::name(format!("User-{}", user_id))::build();
    }
}

pub struct KotlinQuerySelectionsContractTest_Query_CopiedUserResolver {

}

impl KotlinQuerySelectionsContractTest_Query_CopiedUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<User> {
        let selections = ctx.selections();
        let selected_fields = todo!("translate CallExpression at Kotlin line 65");
        observed_selections.set(selected_fields);
        observed_selections_by_id[ctx.arguments.id] = selected_fields;
        let operation = if selections.contains(User::fields::upper_name) { UserWithUpperNameQuery } else { UserFieldsQuery };
        return ctx.query(operation, map_of(todo!("translate BinaryExpression at Kotlin line 73"))).get_user_or_throw();
    }
}

pub struct KotlinQuerySelectionsContractTest_Query_UpperNameFromRssResolver {

}

impl KotlinQuerySelectionsContractTest_Query_UpperNameFromRssResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { todo!("translate SafeQualifiedExpression at Kotlin line 79") }
}

pub struct KotlinQuerySelectionsContractTest_User_UpperNameResolver {

}

impl KotlinQuerySelectionsContractTest_User_UpperNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let name = ctx.get_object_value().get_name_or_throw();
        observed_rss_name.set(name);
        return format!("{}", name).uppercase();
    }
}

pub struct KotlinQuerySelectionsContractTest_User_DisplayNameResolver {

}

impl KotlinQuerySelectionsContractTest_User_DisplayNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let user_id = ctx.get_object_value().get_id_or_throw();
        let viewer_name = todo!("translate SafeQualifiedExpression at Kotlin line 98");
        return format!("{}-displayedBy-{}", user_id, viewer_name);
    }
}

pub struct KotlinQuerySelectionsContractTest_User_DisplayNameFromNullViewerResolver {

}

impl KotlinQuerySelectionsContractTest_User_DisplayNameFromNullViewerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let user_id = ctx.get_object_value().get_id_or_throw();
        let viewer_name = todo!("translate SafeQualifiedExpression at Kotlin line 110").unwrap_or_else(|| "Unknown".to_owned());
        return format!("{}-displayedBy-{}", user_id, viewer_name);
    }
}

pub struct KotlinQuerySelectionsContractTest_User_GreetingResolver {

}

impl KotlinQuerySelectionsContractTest_User_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let user_name = ctx.get_object_value().get_name_or_throw();
        let viewer_id = todo!("translate SafeQualifiedExpression at Kotlin line 122");
        let display_name = todo!("translate SafeQualifiedExpression at Kotlin line 123").unwrap_or_else(|| "UnknownViewer".to_owned());
        return format!("Hello {}, from {} (displayed by {})", user_name, viewer_id, display_name);
    }
}

pub struct KotlinQuerySelectionsContractTest_Mutation_UpdateUserWithViewerInfoResolver {

}

impl KotlinQuerySelectionsContractTest_Mutation_UpdateUserWithViewerInfoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> UpdateResult {
        let user_id = ctx.arguments.user_id;
        let result = ctx.query(ViewerAndUserQuery, map_of(todo!("translate BinaryExpression at Kotlin line 132")));
        let viewer = result.get_viewer_or_throw();
        let user = result.get_user_or_throw();
        let success = viewer != None && user != None;
        let message = todo!("translate WhenExpression at Kotlin line 137");
        return UpdateResult::Builder::new(ctx)::success(success)::message(message)::build();
    }
}
