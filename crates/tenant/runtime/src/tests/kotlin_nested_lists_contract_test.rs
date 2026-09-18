// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/nestedlists/KotlinNestedListsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::execution_context::ExecutionContext;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::resolver::Resolver;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 12
pub struct EchoQuery {

}

impl EchoQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 17
pub struct KotlinNestedListsContractTest {

}

impl KotlinNestedListsContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinNestedListsContractTest_Companion {

}

impl KotlinNestedListsContractTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn input(&self, ctx: ExecutionContext, id: GlobalID<Person>) -> NestedInput {
        let child = Child::Builder::new(ctx)::value(9)::build();
        return NestedInput::Builder::new(ctx)::children2(matrix(child))::children3(cube(child))::statuses2(matrix(Status::active))::statuses3(cube(Status::active))::ids2(matrix(id))::ids3(cube(id))::date_times2(matrix(DATE_TIME))::date_times3(cube(DATE_TIME))::dates2(matrix(DATE))::dates3(cube(DATE))::times2(matrix(TIME))::times3(cube(TIME))::ints2(matrix(9))::ints3(cube(9))::strict(vec![vec![child]])::build();
    }

    fn output(&self, ctx: ExecutionContext, id: GlobalID<Person>) -> NestedOutput {
        let person = Person::Builder::new(ctx)::id(id)::value(9)::build();
        return NestedOutput::Builder::new(ctx)::children2(matrix(person))::children3(cube(person))::interfaces2(matrix(person))::interfaces3(cube(person))::unions2(matrix(person))::unions3(cube(person))::statuses2(matrix(Status::active))::statuses3(cube(Status::active))::ids2(matrix(id))::ids3(cube(id))::date_times2(matrix(DATE_TIME))::date_times3(cube(DATE_TIME))::dates2(matrix(DATE))::dates3(cube(DATE))::times2(matrix(TIME))::times3(cube(TIME))::ints2(matrix(9))::ints3(cube(9))::strict(vec![vec![person]])::build();
    }

    fn assert_input(&self, input: NestedInput, id: GlobalID<Person>) {
        assert_specialized_leaves(map_of(todo!("translate BinaryExpression at Kotlin line 59"), todo!("translate BinaryExpression at Kotlin line 60"), todo!("translate BinaryExpression at Kotlin line 61"), todo!("translate BinaryExpression at Kotlin line 62"), todo!("translate BinaryExpression at Kotlin line 63"), todo!("translate BinaryExpression at Kotlin line 64"), todo!("translate BinaryExpression at Kotlin line 65"), todo!("translate BinaryExpression at Kotlin line 66"), todo!("translate BinaryExpression at Kotlin line 67"), todo!("translate BinaryExpression at Kotlin line 68"), todo!("translate BinaryExpression at Kotlin line 69"), todo!("translate BinaryExpression at Kotlin line 70")), Status::active, id);
        assert_that(todo!("translate PostfixExpression at Kotlin line 75").value).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 76").value).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 77").fallback).is_equal_to(17);
        assert_that(todo!("translate PostfixExpression at Kotlin line 78").fallback).is_equal_to(17);
        assert_that(todo!("translate PostfixExpression at Kotlin line 79")[1]).is_null();
        assert_that(todo!("translate PostfixExpression at Kotlin line 80")[1]).is_null();
        assert_that(input.strict[0][0].value).is_equal_to(9);
    }

    fn assert_output(&self, output: NestedOutput, id: GlobalID<Person>, aliased: bool) {
        let interfaces = output.get_interfaces2(if aliased { "aliasedInterfaces".to_owned() } else { None });
        let unions = output.get_unions3(if aliased { "aliasedUnions".to_owned() } else { None });
        assert_that(todo!("translate PostfixExpression at Kotlin line 91").get_value()).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 92").get_value()).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 93")[1]).is_null();
        assert_that(todo!("translate PostfixExpression at Kotlin line 94")[1]).is_null();
        assert_that(todo!("translate PostfixExpression at Kotlin line 95").get_value()).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 96").get_value()).is_equal_to(9);
        assert_that(todo!("translate PostfixExpression at Kotlin line 97")[0]).is_instance_of(todo!("translate ClassLiteralExpression at Kotlin line 97").java);
        assert_that((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 98")).get_value()).is_equal_to(9);
        assert_that(unions[1]).is_null();
        assert_specialized_leaves(map_of(todo!("translate BinaryExpression at Kotlin line 102"), todo!("translate BinaryExpression at Kotlin line 103"), todo!("translate BinaryExpression at Kotlin line 104"), todo!("translate BinaryExpression at Kotlin line 105"), todo!("translate BinaryExpression at Kotlin line 106"), todo!("translate BinaryExpression at Kotlin line 107"), todo!("translate BinaryExpression at Kotlin line 108"), todo!("translate BinaryExpression at Kotlin line 109"), todo!("translate BinaryExpression at Kotlin line 110"), todo!("translate BinaryExpression at Kotlin line 111"), todo!("translate BinaryExpression at Kotlin line 112"), todo!("translate BinaryExpression at Kotlin line 113")), Status::active, id);
        assert_that(output.get_strict_or_throw()[0][0].get_value()).is_equal_to(9);
        assert_that(output.get_children2()).is_same_as(output.get_children2());
        assert_that(output.get_unions3(if aliased { "aliasedUnions".to_owned() } else { None })).is_same_as(unions);
        let view: NestedFields = output;
        assert_that(view.get_children3_or_throw()).is_same_as(output.get_children3());
        assert_that(view.get_ids2_or_throw(if aliased { "aliasedIDs".to_owned() } else { None })).is_equal_to(matrix(id));
    }
}

pub struct KotlinNestedListsContractTest_VerifyResolver {

}

impl KotlinNestedListsContractTest_VerifyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let id = ctx.global_id_for(Person::reflection, "1".to_owned());
        let input = input(ctx, id);
        assert_input(input, id);
        assert_input(input.to_builder().build(), id);
        let built = output(ctx, id);
        assert_output(built, id, false);
        let nulls = built.to_builder().children2(None).interfaces3(None).unions2(None).statuses2(None).ids3(None).date_times2(None).dates3(None).times2(None).build();
        assert_that(vec![nulls.get_children2(), nulls.get_interfaces3(), nulls.get_unions2(), nulls.get_statuses2(), nulls.get_ids3(), nulls.get_date_times2(), nulls.get_dates3(), nulls.get_times2()]).contains_only_nulls();
        let defaults = NestedInput::Builder::new(ctx)::strict(vec![])::build();
        assert_that(todo!("translate PostfixExpression at Kotlin line 151").value).is_equal_to(7);
        assert_that(todo!("translate PostfixExpression at Kotlin line 152")[1]).is_null();
        assert_that(todo!("translate PostfixExpression at Kotlin line 153")[1]).is_null();
        assert_that(defaults.to_builder().build().default_statuses).is_equal_to(vec![vec![vec![Status::active, None], None], None]);
        let explicit_null = defaults.to_builder().children2(None).default_statuses(None).build();
        assert_that(explicit_null.children2).is_null();
        assert_that(explicit_null.default_statuses).is_null();
        let args = Query_Echo_Arguments::Builder::new(ctx)::input(input)::ids2(matrix(id))::ids3(cube(id))::build();
        assert_that(args.ids2).is_equal_to(matrix(id));
        assert_that(args.ids3).is_equal_to(cube(id));
        assert_that(args.input_data["ids2".to_owned()]).is_equal_to(matrix(GlobalIDCodecDefault::serialize("Person".to_owned(), "1".to_owned())));
        assert_that(args.input_data["ids3".to_owned()]).is_equal_to(cube(GlobalIDCodecDefault::serialize("Person".to_owned(), "1".to_owned())));
        let query = ctx.query(EchoQuery, map_of(todo!("translate BinaryExpression at Kotlin line 164"), todo!("translate BinaryExpression at Kotlin line 164"), todo!("translate BinaryExpression at Kotlin line 164")));
        assert_output(todo!("translate PostfixExpression at Kotlin line 165"), id, true);
        return "ok".to_owned();
    }
}

pub struct KotlinNestedListsContractTest_EchoResolver {

}

impl KotlinNestedListsContractTest_EchoResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> NestedOutput {
        let id = ctx.global_id_for(Person::reflection, "1".to_owned());
        assert_input(todo!("translate PostfixExpression at Kotlin line 174"), id);
        assert_that(ctx.arguments.ids2).is_equal_to(matrix(id));
        assert_that(ctx.arguments.ids3).is_equal_to(cube(id));
        return output(ctx, id);
    }
}

pub struct KotlinNestedListsContractTest_ConnectionResolver {

}

impl KotlinNestedListsContractTest_ConnectionResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> PersonConnection {
        let id = ctx.global_id_for(Person::reflection, "1".to_owned());
        let connection = PersonConnection::Builder::new(ctx)::ids2(matrix(id))::ids3(cube(id))::strict_i_ds(vec![vec![id]])::from_edges(vec![])::build();
        assert_that(connection.get_ids2()).is_equal_to(matrix(id));
        assert_that(connection.get_ids3()).is_equal_to(cube(id));
        let copy = connection.to_builder().build();
        assert_that(copy.get_ids2()).is_equal_to(matrix(id));
        assert_that(copy.get_ids3()).is_equal_to(cube(id));
        let nulls = connection.to_builder().ids2(None).ids3(None).build();
        assert_that(nulls.get_ids2()).is_null();
        assert_that(nulls.get_ids3()).is_null();
        return copy;
    }
}
