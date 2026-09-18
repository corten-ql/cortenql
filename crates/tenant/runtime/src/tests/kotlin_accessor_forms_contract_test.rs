// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/accessorforms/KotlinAccessorFormsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::resolver::Resolver;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_shared_errors::exceptions::ErroneousFieldException;
use vd_shared_errors::exceptions::FieldError;
use vd_shared_errors::exceptions::FrameworkException;
use vd_shared_errors::exceptions::TenantResolverException;

// Kotlin line 20
fn join_reads(reads: Option<String>) -> Inferred { reads.todo!("translate CallExpression at Kotlin line 20") }

// Kotlin line 22
pub struct ContractEngineData {
    pub type_: GraphQLObjectType,
    values: HashMap<String, Option<KotlinAny>>,
}

impl ContractEngineData {
    pub fn new(type_: GraphQLObjectType, values: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { type_, values }
    }

    pub fn get(&self, selection: String) -> Option<KotlinAny> { self.values.get_value(selection).todo!("translate CallExpression at Kotlin line 26") }

    pub fn get_or_null(&self, selection: String) -> Option<KotlinAny> { get(selection) }

    pub fn is_present(&self, selection: String) -> bool { self.values.contains_key(selection) }

    pub fn get_selections(&self) -> Vec<String> { self.values.keys }

    pub async fn fetch(&self, selection: String) -> Option<KotlinAny> { get(selection) }

    pub async fn fetch_or_null(&self, selection: String) -> Option<KotlinAny> { get(selection) }

    pub async fn fetch_selections(&self) -> Vec<String> { self.values.keys }
}

// Kotlin line 41
fn classify(block: Box<dyn Fn() -> Option<KotlinAny>>) -> String { todo!("translate TryExpression at Kotlin line 42") }

// Kotlin line 48
fn classify(label: String, blocks: Box<dyn Fn() -> Option<KotlinAny>>) -> String { todo!("translate StringTemplateExpression at Kotlin line 51") }

// Kotlin line 53
pub struct KotlinAccessorFormsContractTest {

}

impl KotlinAccessorFormsContractTest {
    pub fn new() -> Self {
        Self {  }
    }

// REVIEW excluded engine selector:     pub fn generated_accessors_preserve_data_failure_and_cancellation_behavior_on_both_engines(&self, engine2: bool) {
        todo!("translate CallExpression at Kotlin line 57");
        let result = execute("{ widget { failureReads } }".to_owned());
        let widget = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 64");
        let reads = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 65")).split(";".to_owned()).todo!("translate CallExpression at Kotlin line 65");
        assert!(result.errors.is_empty(), result.errors.to_string());
        todo!("translate ForExpression at Kotlin line 71");
        assert_eq!(vec!["FrameworkException".to_owned(), "FrameworkException".to_owned()], reads.get_value("framework".to_owned()));
        todo!("translate ForExpression at Kotlin line 75");
    }
}

pub struct KotlinAccessorFormsContractTest_Query_WidgetResolver {

}

impl KotlinAccessorFormsContractTest_Query_WidgetResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Widget::Builder::new(ctx)::build() }
}

pub struct KotlinAccessorFormsContractTest_Widget_NameResolver {

}

impl KotlinAccessorFormsContractTest_Widget_NameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "widget".to_owned() }
}

pub struct KotlinAccessorFormsContractTest_Widget_NicknameResolver {

}

impl KotlinAccessorFormsContractTest_Widget_NicknameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { None }
}

pub struct KotlinAccessorFormsContractTest_Widget_BrokenResolver {

}

impl KotlinAccessorFormsContractTest_Widget_BrokenResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("map exception to Result at Kotlin line 97") }
}

pub struct KotlinAccessorFormsContractTest_Widget_BrokenByErrorResolver {

}

impl KotlinAccessorFormsContractTest_Widget_BrokenByErrorResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { TODO::new() }
}

pub struct KotlinAccessorFormsContractTest_Widget_NullReadsResolver {

}

impl KotlinAccessorFormsContractTest_Widget_NullReadsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let widget = ctx.get_object_value();
        return join_reads(widget.get_nickname_or_throw(), widget.get_nickname());
    }
}

pub struct KotlinAccessorFormsContractTest_Widget_UnselectedStrictReadResolver {

}

impl KotlinAccessorFormsContractTest_Widget_UnselectedStrictReadResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get_nickname_or_throw() }
}

pub struct KotlinAccessorFormsContractTest_Widget_UnselectedSoftReadResolver {

}

impl KotlinAccessorFormsContractTest_Widget_UnselectedSoftReadResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get_nickname() }
}

pub struct KotlinAccessorFormsContractTest_Widget_AliasedReadsResolver {

}

impl KotlinAccessorFormsContractTest_Widget_AliasedReadsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let widget = ctx.get_object_value();
        return join_reads(widget.get_name_or_throw("alias".to_owned()), widget.get_name("alias".to_owned()));
    }
}

pub struct KotlinAccessorFormsContractTest_Widget_UnaliasedReadResolver {

}

impl KotlinAccessorFormsContractTest_Widget_UnaliasedReadResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { ctx.get_object_value().get_name_or_throw() }
}

pub struct KotlinAccessorFormsContractTest_Widget_BuilderUnsetReadResolver {

}

impl KotlinAccessorFormsContractTest_Widget_BuilderUnsetReadResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Inferred { Widget::Builder::new(ctx)::name("built".to_owned())::build()::get_nickname() }
}

pub struct KotlinAccessorFormsContractTest_Widget_FailureReadsResolver {

}

impl KotlinAccessorFormsContractTest_Widget_FailureReadsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        todo!("translate NamedFunction at Kotlin line 144");
        let resolver = ctx.get_object_value();
        let stored = widget(ErroneousFieldException::new(vec![FieldError::new("boom".to_owned())]));
        let wrapped = widget(FrameworkException::new("boom".to_owned(), TenantResolverException::new(IllegalStateException::new(), "Widget.name".to_owned())));
        let framework = widget(FrameworkException::new("boom".to_owned()));
        let cancellation = widget(CancellationException::new("boom".to_owned()));
        let wrapped_cancellation = widget(FrameworkException::new("boom".to_owned(), TenantResolverException::new(CancellationException::new("boom".to_owned()), "Widget.name".to_owned())));
        return vec![classify("resolver".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 160"), todo!("translate CallableReferenceExpression at Kotlin line 160")), classify("resolverError".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 161"), todo!("translate CallableReferenceExpression at Kotlin line 161")), classify("stored".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 162"), todo!("translate CallableReferenceExpression at Kotlin line 162")), classify("wrapped".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 163"), todo!("translate CallableReferenceExpression at Kotlin line 163")), classify("framework".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 164"), todo!("translate CallableReferenceExpression at Kotlin line 164")), classify("cancellation".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 165"), todo!("translate CallableReferenceExpression at Kotlin line 165")), classify("wrappedCancellation".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 166"), todo!("translate CallableReferenceExpression at Kotlin line 166"))].join_to_string(";".to_owned());
    }
}

pub struct KotlinAccessorFormsContractTest_Widget_InvalidValueReadsResolver {

}

impl KotlinAccessorFormsContractTest_Widget_InvalidValueReadsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let non_null = raw_widget(ctx, "requiredName".to_owned(), None);
        let list_element = raw_widget(ctx, "strictTags".to_owned(), vec![None]);
        let list = raw_widget(ctx, "tags".to_owned(), "not-a-list".to_owned());
        let object_value = raw_widget(ctx, "child".to_owned(), "not-an-object".to_owned());
        let other_type = ctx.schema.schema.get_object_type("Other".to_owned());
        let other = ContractEngineData::new(other_type, map_of(todo!("translate BinaryExpression at Kotlin line 179")));
        let concrete_type = raw_widget(ctx, "child".to_owned(), other);
        let interface_type = raw_widget(ctx, "abstractChild".to_owned(), other);
        let object_list_element = raw_widget(ctx, "children".to_owned(), vec![other]);
        return vec![classify("nonNull".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 184"), todo!("translate CallableReferenceExpression at Kotlin line 184")), classify("listElement".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 185"), todo!("translate CallableReferenceExpression at Kotlin line 185")), classify("list".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 186"), todo!("translate CallableReferenceExpression at Kotlin line 186")), classify("object".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 187"), todo!("translate CallableReferenceExpression at Kotlin line 187")), classify("concreteType".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 188"), todo!("translate CallableReferenceExpression at Kotlin line 188")), classify("interfaceType".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 189"), todo!("translate CallableReferenceExpression at Kotlin line 189")), classify("objectListElement".to_owned(), todo!("translate CallableReferenceExpression at Kotlin line 190"), todo!("translate CallableReferenceExpression at Kotlin line 190"))].join_to_string(";".to_owned());
    }
}

pub struct KotlinAccessorFormsContractTest_Companion {

}

impl KotlinAccessorFormsContractTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    fn raw_widget(&self, context: InternalContext, field: String, value: Option<KotlinAny>) -> Widget {
        let type_ = context.schema.schema.get_object_type("Widget".to_owned());
        return Widget::new(context, ContractEngineData::new(type_, map_of(todo!("translate BinaryExpression at Kotlin line 202"))));
    }
}
