// Generated from the GraphQL schema. Do not edit.

::viaduct_tenant_api::graphql_object! {
    pub struct CustomQuery = "CustomQuery", CustomQueryBuilder;
}
impl CustomQuery {
    pub fn greeting(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("greeting", None)
    }
    /// Like [`greeting`](Self::greeting), but gives the failure if there was one.
    pub fn greeting_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("greeting", None)
    }
    pub fn selected_greeting(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("selectedGreeting", None)
    }
    /// Like [`selected_greeting`](Self::selected_greeting), but gives the failure if there was one.
    pub fn selected_greeting_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("selectedGreeting", None)
    }
    pub fn queried_greeting(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("queriedGreeting", None)
    }
    /// Like [`queried_greeting`](Self::queried_greeting), but gives the failure if there was one.
    pub fn queried_greeting_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("queriedGreeting", None)
    }
    pub fn inner(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("inner", None)
    }
    /// Like [`inner`](Self::inner), but gives the failure if there was one.
    pub fn inner_or_throw(&self) -> ::viaduct_tenant_api::Result<i32> {
        self.0.read_or_throw("inner", None)
    }
    pub fn outer(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("outer", None)
    }
    /// Like [`outer`](Self::outer), but gives the failure if there was one.
    pub fn outer_or_throw(&self) -> ::viaduct_tenant_api::Result<i32> {
        self.0.read_or_throw("outer", None)
    }
    pub fn choose(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("choose", None)
    }
    /// Like [`choose`](Self::choose), but gives the failure if there was one.
    pub fn choose_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("choose", None)
    }
    pub fn chosen(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("chosen", None)
    }
    /// Like [`chosen`](Self::chosen), but gives the failure if there was one.
    pub fn chosen_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("chosen", None)
    }
    pub fn parents(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Parent>>>> {
        self.0.read("parents", None)
    }
    /// Like [`parents`](Self::parents), but gives the failure if there was one.
    pub fn parents_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Parent>>>> {
        self.0.read_or_throw("parents", None)
    }
    pub fn items(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Item>>> {
        self.0.read("items", None)
    }
    /// Like [`items`](Self::items), but gives the failure if there was one.
    pub fn items_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Item>>> {
        self.0.read_or_throw("items", None)
    }
}
impl CustomQueryBuilder {
    pub fn greeting(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("greeting", value.into_field());
        self
    }
    pub fn selected_greeting(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("selectedGreeting", value.into_field());
        self
    }
    pub fn queried_greeting(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("queriedGreeting", value.into_field());
        self
    }
    pub fn inner(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<i32>) -> Self {
        self.0.put("inner", value.into_field());
        self
    }
    pub fn outer(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<i32>) -> Self {
        self.0.put("outer", value.into_field());
        self
    }
    pub fn choose(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("choose", value.into_field());
        self
    }
    pub fn chosen(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("chosen", value.into_field());
        self
    }
    pub fn parents(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Option<Parent>>>>) -> Self {
        self.0.put("parents", value.into_field());
        self
    }
    pub fn items(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Item>>>) -> Self {
        self.0.put("items", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Query for CustomQuery {}
/// The fields of [`CustomQuery`].
pub mod custom_query {
    ::viaduct_tenant_api::graphql_fields! {
        pub Greeting: super::CustomQuery, "greeting" => Option<String>;
        pub SelectedGreeting: super::CustomQuery, "selectedGreeting" => Option<String>;
        pub QueriedGreeting: super::CustomQuery, "queriedGreeting" => Option<String>;
        pub Inner: super::CustomQuery, "inner" => i32;
        pub Outer: super::CustomQuery, "outer" => i32;
        pub Choose: super::CustomQuery, "choose" => Option<String>;
        pub Chosen: super::CustomQuery, "chosen" => Option<String>;
        pub Parents: super::CustomQuery, "parents" => Option<Vec<Option<super::Parent>>>, composite super::Parent;
        pub Items: super::CustomQuery, "items" => Option<Vec<super::Item>>, composite super::Item;
        pub Typename: super::CustomQuery, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.greeting`.
    pub struct CustomQueryGreetingArguments = "CustomQuery_Greeting_Arguments", CustomQueryGreetingArgumentsBuilder, arguments of "CustomQuery", "greeting";
}
impl CustomQueryGreetingArguments {
    pub fn name(&self) -> ::viaduct_tenant_api::Result<String> {
        self.0.read("name")
    }
    pub fn mark(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("mark")
    }
}
impl CustomQueryGreetingArgumentsBuilder {
    pub fn name(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<String>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    pub fn mark(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("mark", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryGreetingArguments`].
pub mod custom_query_greeting_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Name: super::CustomQueryGreetingArguments, "name";
        pub Mark: super::CustomQueryGreetingArguments, "mark";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Greeting {
    type Query = CustomQuery;
    type Arguments = CustomQueryGreetingArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Greeting {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Greeting {}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::SelectedGreeting {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::SelectedGreeting {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::SelectedGreeting {}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::QueriedGreeting {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::QueriedGreeting {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::QueriedGreeting {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.inner`.
    pub struct CustomQueryInnerArguments = "CustomQuery_Inner_Arguments", CustomQueryInnerArgumentsBuilder, arguments of "CustomQuery", "inner";
}
impl CustomQueryInnerArguments {
    pub fn inp(&self) -> ::viaduct_tenant_api::Result<Option<InputWithDefaults>> {
        self.0.read("inp")
    }
}
impl CustomQueryInnerArgumentsBuilder {
    pub fn inp(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<InputWithDefaults>>) -> Self {
        self.0.put("inp", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryInnerArguments`].
pub mod custom_query_inner_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Inp: super::CustomQueryInnerArguments, "inp";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Inner {
    type Query = CustomQuery;
    type Arguments = CustomQueryInnerArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Inner {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Inner {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.outer`.
    pub struct CustomQueryOuterArguments = "CustomQuery_Outer_Arguments", CustomQueryOuterArgumentsBuilder, arguments of "CustomQuery", "outer";
}
impl CustomQueryOuterArguments {
    pub fn arg(&self) -> ::viaduct_tenant_api::Result<InputWithDefaults> {
        self.0.read("arg")
    }
}
impl CustomQueryOuterArgumentsBuilder {
    pub fn arg(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<InputWithDefaults>) -> Self {
        self.0.put("arg", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryOuterArguments`].
pub mod custom_query_outer_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Arg: super::CustomQueryOuterArguments, "arg";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Outer {
    type Query = CustomQuery;
    type Arguments = CustomQueryOuterArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Outer {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Outer {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.choose`.
    pub struct CustomQueryChooseArguments = "CustomQuery_Choose_Arguments", CustomQueryChooseArgumentsBuilder, arguments of "CustomQuery", "choose";
}
impl CustomQueryChooseArguments {
    pub fn choice(&self) -> ::viaduct_tenant_api::Result<Choice> {
        self.0.read("choice")
    }
}
impl CustomQueryChooseArgumentsBuilder {
    pub fn choice(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Choice>) -> Self {
        self.0.put("choice", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryChooseArguments`].
pub mod custom_query_choose_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Choice: super::CustomQueryChooseArguments, "choice";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Choose {
    type Query = CustomQuery;
    type Arguments = CustomQueryChooseArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Choose {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Choose {}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Chosen {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Chosen {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Chosen {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.parents`.
    pub struct CustomQueryParentsArguments = "CustomQuery_Parents_Arguments", CustomQueryParentsArgumentsBuilder, arguments of "CustomQuery", "parents";
}
impl CustomQueryParentsArguments {
    pub fn names(&self) -> ::viaduct_tenant_api::Result<Vec<String>> {
        self.0.read("names")
    }
}
impl CustomQueryParentsArgumentsBuilder {
    pub fn names(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<String>>) -> Self {
        self.0.put("names", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryParentsArguments`].
pub mod custom_query_parents_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Names: super::CustomQueryParentsArguments, "names";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Parents {
    type Query = CustomQuery;
    type Arguments = CustomQueryParentsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Parents {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Parents {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomQuery.items`.
    pub struct CustomQueryItemsArguments = "CustomQuery_Items_Arguments", CustomQueryItemsArgumentsBuilder, arguments of "CustomQuery", "items";
}
impl CustomQueryItemsArguments {
    pub fn modes(&self) -> ::viaduct_tenant_api::Result<Vec<String>> {
        self.0.read("modes")
    }
}
impl CustomQueryItemsArgumentsBuilder {
    pub fn modes(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<String>>) -> Self {
        self.0.put("modes", value.into_field());
        self
    }
}
/// The fields of [`CustomQueryItemsArguments`].
pub mod custom_query_items_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Modes: super::CustomQueryItemsArguments, "modes";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_query::Items {
    type Query = CustomQuery;
    type Arguments = CustomQueryItemsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_query::Items {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for custom_query::Items {}

::viaduct_tenant_api::graphql_object! {
    pub struct CustomMutation = "CustomMutation", CustomMutationBuilder;
}
impl CustomMutation {
    pub fn save(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("save", None)
    }
    /// Like [`save`](Self::save), but gives the failure if there was one.
    pub fn save_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("save", None)
    }
    pub fn relay(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("relay", None)
    }
    /// Like [`relay`](Self::relay), but gives the failure if there was one.
    pub fn relay_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("relay", None)
    }
}
impl CustomMutationBuilder {
    pub fn save(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("save", value.into_field());
        self
    }
    pub fn relay(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("relay", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Mutation for CustomMutation {}
/// The fields of [`CustomMutation`].
pub mod custom_mutation {
    ::viaduct_tenant_api::graphql_fields! {
        pub Save: super::CustomMutation, "save" => Option<String>;
        pub Relay: super::CustomMutation, "relay" => Option<String>;
        pub Typename: super::CustomMutation, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomMutation.save`.
    pub struct CustomMutationSaveArguments = "CustomMutation_Save_Arguments", CustomMutationSaveArgumentsBuilder, arguments of "CustomMutation", "save";
}
impl CustomMutationSaveArguments {
    pub fn content(&self) -> ::viaduct_tenant_api::Result<String> {
        self.0.read("content")
    }
}
impl CustomMutationSaveArgumentsBuilder {
    pub fn content(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<String>) -> Self {
        self.0.put("content", value.into_field());
        self
    }
}
/// The fields of [`CustomMutationSaveArguments`].
pub mod custom_mutation_save_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Content: super::CustomMutationSaveArguments, "content";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_mutation::Save {
    type Query = CustomQuery;
    type Arguments = CustomMutationSaveArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_mutation::Save {}
impl ::viaduct_tenant_api::resolver::MutationField for custom_mutation::Save {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `CustomMutation.relay`.
    pub struct CustomMutationRelayArguments = "CustomMutation_Relay_Arguments", CustomMutationRelayArgumentsBuilder, arguments of "CustomMutation", "relay";
}
impl CustomMutationRelayArguments {
    pub fn content(&self) -> ::viaduct_tenant_api::Result<String> {
        self.0.read("content")
    }
}
impl CustomMutationRelayArgumentsBuilder {
    pub fn content(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<String>) -> Self {
        self.0.put("content", value.into_field());
        self
    }
}
/// The fields of [`CustomMutationRelayArguments`].
pub mod custom_mutation_relay_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Content: super::CustomMutationRelayArguments, "content";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for custom_mutation::Relay {
    type Query = CustomQuery;
    type Arguments = CustomMutationRelayArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for custom_mutation::Relay {}
impl ::viaduct_tenant_api::resolver::MutationField for custom_mutation::Relay {}

::viaduct_tenant_api::graphql_input! {
    pub struct InputWithDefaults = "InputWithDefaults", InputWithDefaultsBuilder;
}
impl InputWithDefaults {
    pub fn x(&self) -> ::viaduct_tenant_api::Result<i32> {
        self.0.read("x")
    }
}
impl InputWithDefaultsBuilder {
    pub fn x(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<i32>) -> Self {
        self.0.put("x", value.into_field());
        self
    }
}
/// The fields of [`InputWithDefaults`].
pub mod input_with_defaults {
    ::viaduct_tenant_api::graphql_fields! {
        pub X: super::InputWithDefaults, "x";
    }
}

::viaduct_tenant_api::graphql_input! {
    pub struct Choice = "Choice", ChoiceBuilder;
}
impl Choice {
    pub fn text(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("text")
    }
    pub fn number(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("number")
    }
}
impl ChoiceBuilder {
    pub fn text(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("text", value.into_field());
        self
    }
    pub fn number(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("number", value.into_field());
        self
    }
}
/// The fields of [`Choice`].
pub mod choice {
    ::viaduct_tenant_api::graphql_fields! {
        pub Text: super::Choice, "text";
        pub Number: super::Choice, "number";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct Parent = "Parent", ParentBuilder;
}
impl Parent {
    pub fn name(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("name", None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn name_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("name", None)
    }
    pub fn first_child(&self) -> ::viaduct_tenant_api::Result<Option<Child>> {
        self.0.read("firstChild", None)
    }
    /// Like [`first_child`](Self::first_child), but gives the failure if there was one.
    pub fn first_child_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Child>> {
        self.0.read_or_throw("firstChild", None)
    }
    pub fn second_child(&self) -> ::viaduct_tenant_api::Result<Option<Child>> {
        self.0.read("secondChild", None)
    }
    /// Like [`second_child`](Self::second_child), but gives the failure if there was one.
    pub fn second_child_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Child>> {
        self.0.read_or_throw("secondChild", None)
    }
}
impl ParentBuilder {
    pub fn name(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    pub fn first_child(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Child>>) -> Self {
        self.0.put("firstChild", value.into_field());
        self
    }
    pub fn second_child(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Child>>) -> Self {
        self.0.put("secondChild", value.into_field());
        self
    }
}
/// The fields of [`Parent`].
pub mod parent {
    ::viaduct_tenant_api::graphql_fields! {
        pub Name: super::Parent, "name" => Option<String>;
        pub FirstChild: super::Parent, "firstChild" => Option<super::Child>, composite super::Child;
        pub SecondChild: super::Parent, "secondChild" => Option<super::Child>, composite super::Child;
        pub Typename: super::Parent, "__typename";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for parent::FirstChild {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for parent::FirstChild {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for parent::FirstChild {}
impl ::viaduct_tenant_api::resolver::ResolverField for parent::SecondChild {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for parent::SecondChild {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for parent::SecondChild {}

::viaduct_tenant_api::graphql_object! {
    pub struct Child = "Child", ChildBuilder;
}
impl Child {
    pub fn parent(&self) -> ::viaduct_tenant_api::Result<Option<Parent>> {
        self.0.read("parent", None)
    }
    /// Like [`parent`](Self::parent), but gives the failure if there was one.
    pub fn parent_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Parent>> {
        self.0.read_or_throw("parent", None)
    }
    pub fn parent_name(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("parentName", None)
    }
    /// Like [`parent_name`](Self::parent_name), but gives the failure if there was one.
    pub fn parent_name_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("parentName", None)
    }
}
impl ChildBuilder {
    pub fn parent(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Parent>>) -> Self {
        self.0.put("parent", value.into_field());
        self
    }
    pub fn parent_name(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("parentName", value.into_field());
        self
    }
}
/// The fields of [`Child`].
pub mod child {
    ::viaduct_tenant_api::graphql_fields! {
        pub Parent: super::Child, "parent" => Option<super::Parent>, composite super::Parent;
        pub ParentName: super::Child, "parentName" => Option<String>;
        pub Typename: super::Child, "__typename";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for child::ParentName {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for child::ParentName {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for child::ParentName {}

::viaduct_tenant_api::graphql_object! {
    pub struct Item = "Item", ItemBuilder;
}
impl Item {
    pub fn mode(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("mode", None)
    }
    /// Like [`mode`](Self::mode), but gives the failure if there was one.
    pub fn mode_or_throw(&self) -> ::viaduct_tenant_api::Result<String> {
        self.0.read_or_throw("mode", None)
    }
    pub fn value(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("value", None)
    }
    /// Like [`value`](Self::value), but gives the failure if there was one.
    pub fn value_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("value", None)
    }
}
impl ItemBuilder {
    pub fn mode(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<String>) -> Self {
        self.0.put("mode", value.into_field());
        self
    }
    pub fn value(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("value", value.into_field());
        self
    }
}
/// The fields of [`Item`].
pub mod item {
    ::viaduct_tenant_api::graphql_fields! {
        pub Mode: super::Item, "mode" => String;
        pub Value: super::Item, "value" => Option<String>;
        pub Typename: super::Item, "__typename";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for item::Value {
    type Query = CustomQuery;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::BatchedField for item::Value {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for item::Value {}

::viaduct_tenant_api::graphql_object! {
    /// Information about pagination in a connection.
    /// Part of the Relay Connection specification.
    pub struct PageInfo = "PageInfo", PageInfoBuilder;
}
impl PageInfo {
    /// When paginating forwards, are there more items?
    pub fn has_next_page(&self) -> ::viaduct_tenant_api::Result<Option<bool>> {
        self.0.read("hasNextPage", None)
    }
    /// Like [`has_next_page`](Self::has_next_page), but gives the failure if there was one.
    pub fn has_next_page_or_throw(&self) -> ::viaduct_tenant_api::Result<bool> {
        self.0.read_or_throw("hasNextPage", None)
    }
    /// When paginating backwards, are there more items?
    pub fn has_previous_page(&self) -> ::viaduct_tenant_api::Result<Option<bool>> {
        self.0.read("hasPreviousPage", None)
    }
    /// Like [`has_previous_page`](Self::has_previous_page), but gives the failure if there was one.
    pub fn has_previous_page_or_throw(&self) -> ::viaduct_tenant_api::Result<bool> {
        self.0.read_or_throw("hasPreviousPage", None)
    }
    /// When paginating backwards, the cursor to continue.
    pub fn start_cursor(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("startCursor", None)
    }
    /// Like [`start_cursor`](Self::start_cursor), but gives the failure if there was one.
    pub fn start_cursor_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("startCursor", None)
    }
    /// When paginating forwards, the cursor to continue.
    pub fn end_cursor(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read("endCursor", None)
    }
    /// Like [`end_cursor`](Self::end_cursor), but gives the failure if there was one.
    pub fn end_cursor_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<String>> {
        self.0.read_or_throw("endCursor", None)
    }
}
impl PageInfoBuilder {
    pub fn has_next_page(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<bool>) -> Self {
        self.0.put("hasNextPage", value.into_field());
        self
    }
    pub fn has_previous_page(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<bool>) -> Self {
        self.0.put("hasPreviousPage", value.into_field());
        self
    }
    pub fn start_cursor(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("startCursor", value.into_field());
        self
    }
    pub fn end_cursor(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<String>>) -> Self {
        self.0.put("endCursor", value.into_field());
        self
    }
}
/// The fields of [`PageInfo`].
pub mod page_info {
    ::viaduct_tenant_api::graphql_fields! {
        pub HasNextPage: super::PageInfo, "hasNextPage" => bool;
        pub HasPreviousPage: super::PageInfo, "hasPreviousPage" => bool;
        pub StartCursor: super::PageInfo, "startCursor" => Option<String>;
        pub EndCursor: super::PageInfo, "endCursor" => Option<String>;
        pub Typename: super::PageInfo, "__typename";
    }
}
