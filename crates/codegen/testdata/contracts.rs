// Generated from the GraphQL schema. Do not edit.

::cortenql_module::api::graphql_object! {
    /// The type `CustomQuery` of the schema.
    pub struct CustomQuery = "CustomQuery", CustomQueryBuilder;
}
impl CustomQuery {
    /// The field `greeting`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("greeting", ::std::option::Option::None)
    }
    /// Like [`greeting`](Self::greeting), but gives the failure if there was one.
    pub fn try_greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("greeting", ::std::option::Option::None)
    }
    /// The field `selectedGreeting`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn selected_greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("selectedGreeting", ::std::option::Option::None)
    }
    /// Like [`selected_greeting`](Self::selected_greeting), but gives the failure if there was one.
    pub fn try_selected_greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("selectedGreeting", ::std::option::Option::None)
    }
    /// The field `queriedGreeting`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn queried_greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("queriedGreeting", ::std::option::Option::None)
    }
    /// Like [`queried_greeting`](Self::queried_greeting), but gives the failure if there was one.
    pub fn try_queried_greeting(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("queriedGreeting", ::std::option::Option::None)
    }
    /// The field `inner`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn inner(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("inner", ::std::option::Option::None)
    }
    /// Like [`inner`](Self::inner), but gives the failure if there was one.
    pub fn try_inner(&self) -> ::cortenql_module::api::Result<i32> {
        self.0.try_read("inner", ::std::option::Option::None)
    }
    /// The field `outer`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn outer(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("outer", ::std::option::Option::None)
    }
    /// Like [`outer`](Self::outer), but gives the failure if there was one.
    pub fn try_outer(&self) -> ::cortenql_module::api::Result<i32> {
        self.0.try_read("outer", ::std::option::Option::None)
    }
    /// The field `choose`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn choose(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("choose", ::std::option::Option::None)
    }
    /// Like [`choose`](Self::choose), but gives the failure if there was one.
    pub fn try_choose(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("choose", ::std::option::Option::None)
    }
    /// The field `chosen`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn chosen(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("chosen", ::std::option::Option::None)
    }
    /// Like [`chosen`](Self::chosen), but gives the failure if there was one.
    pub fn try_chosen(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("chosen", ::std::option::Option::None)
    }
    /// The field `parents`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn parents(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<Parent>>>> {
        self.0.read("parents", ::std::option::Option::None)
    }
    /// Like [`parents`](Self::parents), but gives the failure if there was one.
    pub fn try_parents(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<Parent>>>> {
        self.0.try_read("parents", ::std::option::Option::None)
    }
    /// The field `items`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn items(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Item>>> {
        self.0.read("items", ::std::option::Option::None)
    }
    /// Like [`items`](Self::items), but gives the failure if there was one.
    pub fn try_items(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Item>>> {
        self.0.try_read("items", ::std::option::Option::None)
    }
}
impl CustomQueryBuilder {
    /// Sets the field `greeting`.
    pub fn greeting(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("greeting", value.into_field());
        self
    }
    /// Sets the field `selectedGreeting`.
    pub fn selected_greeting(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("selectedGreeting", value.into_field());
        self
    }
    /// Sets the field `queriedGreeting`.
    pub fn queried_greeting(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("queriedGreeting", value.into_field());
        self
    }
    /// Sets the field `inner`.
    pub fn inner(mut self, value: impl ::cortenql_module::api::output_value::IntoField<i32>) -> Self {
        self.0.put("inner", value.into_field());
        self
    }
    /// Sets the field `outer`.
    pub fn outer(mut self, value: impl ::cortenql_module::api::output_value::IntoField<i32>) -> Self {
        self.0.put("outer", value.into_field());
        self
    }
    /// Sets the field `choose`.
    pub fn choose(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("choose", value.into_field());
        self
    }
    /// Sets the field `chosen`.
    pub fn chosen(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("chosen", value.into_field());
        self
    }
    /// Sets the field `parents`.
    pub fn parents(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<::std::option::Option<Parent>>>>) -> Self {
        self.0.put("parents", value.into_field());
        self
    }
    /// Sets the field `items`.
    pub fn items(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<Item>>>) -> Self {
        self.0.put("items", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::Query for CustomQuery {}
/// Markers for the fields of [`CustomQuery`], which name a field in resolvers and selections.
pub mod custom_query {
    ::cortenql_module::api::graphql_fields! {
        /// The field `greeting` of [`CustomQuery`](super::CustomQuery).
        pub Greeting: super::CustomQuery, "greeting" => ::std::option::Option<::std::string::String>;
        /// The field `selectedGreeting` of [`CustomQuery`](super::CustomQuery).
        pub SelectedGreeting: super::CustomQuery, "selectedGreeting" => ::std::option::Option<::std::string::String>;
        /// The field `queriedGreeting` of [`CustomQuery`](super::CustomQuery).
        pub QueriedGreeting: super::CustomQuery, "queriedGreeting" => ::std::option::Option<::std::string::String>;
        /// The field `inner` of [`CustomQuery`](super::CustomQuery).
        pub Inner: super::CustomQuery, "inner" => i32;
        /// The field `outer` of [`CustomQuery`](super::CustomQuery).
        pub Outer: super::CustomQuery, "outer" => i32;
        /// The field `choose` of [`CustomQuery`](super::CustomQuery).
        pub Choose: super::CustomQuery, "choose" => ::std::option::Option<::std::string::String>;
        /// The field `chosen` of [`CustomQuery`](super::CustomQuery).
        pub Chosen: super::CustomQuery, "chosen" => ::std::option::Option<::std::string::String>;
        /// The field `parents` of [`CustomQuery`](super::CustomQuery).
        pub Parents: super::CustomQuery, "parents" => ::std::option::Option<::std::vec::Vec<::std::option::Option<super::Parent>>>, composite super::Parent;
        /// The field `items` of [`CustomQuery`](super::CustomQuery).
        pub Items: super::CustomQuery, "items" => ::std::option::Option<::std::vec::Vec<super::Item>>, composite super::Item;
        /// The name of the object type, for selections.
        pub Typename: super::CustomQuery, "__typename";
    }
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.greeting`.")]
    pub struct CustomQueryGreetingArguments = "CustomQuery_Greeting_Arguments", CustomQueryGreetingArgumentsBuilder, arguments of "CustomQuery", "greeting";
}
impl CustomQueryGreetingArguments {
    /// The value of `name`.
    pub fn name(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.read("name")
    }
    /// The value of `mark`.
    pub fn mark(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("mark")
    }
}
impl CustomQueryGreetingArgumentsBuilder {
    /// Sets the field `name`.
    pub fn name(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    /// Sets the field `mark`.
    pub fn mark(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("mark", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryGreetingArguments`], which name a field in resolvers and selections.
pub mod custom_query_greeting_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `name` of [`CustomQueryGreetingArguments`](super::CustomQueryGreetingArguments).
        pub Name: super::CustomQueryGreetingArguments, "name";
        /// The field `mark` of [`CustomQueryGreetingArguments`](super::CustomQueryGreetingArguments).
        pub Mark: super::CustomQueryGreetingArguments, "mark";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Greeting {
    type Arguments = CustomQueryGreetingArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Greeting {
    type Query = CustomQuery;
    type Arguments = CustomQueryGreetingArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Greeting {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Greeting {}
impl ::cortenql_module::api::access_check::OwnField for custom_query::SelectedGreeting {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::SelectedGreeting {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::SelectedGreeting {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::SelectedGreeting {}
impl ::cortenql_module::api::access_check::OwnField for custom_query::QueriedGreeting {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::QueriedGreeting {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::QueriedGreeting {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::QueriedGreeting {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.inner`.")]
    pub struct CustomQueryInnerArguments = "CustomQuery_Inner_Arguments", CustomQueryInnerArgumentsBuilder, arguments of "CustomQuery", "inner";
}
impl CustomQueryInnerArguments {
    /// The value of `inp`.
    pub fn inp(&self) -> ::cortenql_module::api::Result<::std::option::Option<InputWithDefaults>> {
        self.0.read("inp")
    }
}
impl CustomQueryInnerArgumentsBuilder {
    /// Sets the field `inp`.
    pub fn inp(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<InputWithDefaults>>) -> Self {
        self.0.put("inp", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryInnerArguments`], which name a field in resolvers and selections.
pub mod custom_query_inner_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `inp` of [`CustomQueryInnerArguments`](super::CustomQueryInnerArguments).
        pub Inp: super::CustomQueryInnerArguments, "inp";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Inner {
    type Arguments = CustomQueryInnerArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Inner {
    type Query = CustomQuery;
    type Arguments = CustomQueryInnerArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Inner {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Inner {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.outer`.")]
    pub struct CustomQueryOuterArguments = "CustomQuery_Outer_Arguments", CustomQueryOuterArgumentsBuilder, arguments of "CustomQuery", "outer";
}
impl CustomQueryOuterArguments {
    /// The value of `arg`.
    pub fn arg(&self) -> ::cortenql_module::api::Result<InputWithDefaults> {
        self.0.read("arg")
    }
}
impl CustomQueryOuterArgumentsBuilder {
    /// Sets the field `arg`.
    pub fn arg(mut self, value: impl ::cortenql_module::api::output_value::IntoField<InputWithDefaults>) -> Self {
        self.0.put("arg", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryOuterArguments`], which name a field in resolvers and selections.
pub mod custom_query_outer_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `arg` of [`CustomQueryOuterArguments`](super::CustomQueryOuterArguments).
        pub Arg: super::CustomQueryOuterArguments, "arg";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Outer {
    type Arguments = CustomQueryOuterArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Outer {
    type Query = CustomQuery;
    type Arguments = CustomQueryOuterArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Outer {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Outer {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.choose`.")]
    pub struct CustomQueryChooseArguments = "CustomQuery_Choose_Arguments", CustomQueryChooseArgumentsBuilder, arguments of "CustomQuery", "choose";
}
impl CustomQueryChooseArguments {
    /// The value of `choice`.
    pub fn choice(&self) -> ::cortenql_module::api::Result<Choice> {
        self.0.read("choice")
    }
}
impl CustomQueryChooseArgumentsBuilder {
    /// Sets the field `choice`.
    pub fn choice(mut self, value: impl ::cortenql_module::api::output_value::IntoField<Choice>) -> Self {
        self.0.put("choice", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryChooseArguments`], which name a field in resolvers and selections.
pub mod custom_query_choose_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `choice` of [`CustomQueryChooseArguments`](super::CustomQueryChooseArguments).
        pub Choice: super::CustomQueryChooseArguments, "choice";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Choose {
    type Arguments = CustomQueryChooseArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Choose {
    type Query = CustomQuery;
    type Arguments = CustomQueryChooseArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Choose {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Choose {}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Chosen {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Chosen {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Chosen {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Chosen {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.parents`.")]
    pub struct CustomQueryParentsArguments = "CustomQuery_Parents_Arguments", CustomQueryParentsArgumentsBuilder, arguments of "CustomQuery", "parents";
}
impl CustomQueryParentsArguments {
    /// The value of `names`.
    pub fn names(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<::std::string::String>> {
        self.0.read("names")
    }
}
impl CustomQueryParentsArgumentsBuilder {
    /// Sets the field `names`.
    pub fn names(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<::std::string::String>>) -> Self {
        self.0.put("names", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryParentsArguments`], which name a field in resolvers and selections.
pub mod custom_query_parents_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `names` of [`CustomQueryParentsArguments`](super::CustomQueryParentsArguments).
        pub Names: super::CustomQueryParentsArguments, "names";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Parents {
    type Arguments = CustomQueryParentsArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Parents {
    type Query = CustomQuery;
    type Arguments = CustomQueryParentsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Parents {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Parents {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomQuery.items`.")]
    pub struct CustomQueryItemsArguments = "CustomQuery_Items_Arguments", CustomQueryItemsArgumentsBuilder, arguments of "CustomQuery", "items";
}
impl CustomQueryItemsArguments {
    /// The value of `modes`.
    pub fn modes(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<::std::string::String>> {
        self.0.read("modes")
    }
}
impl CustomQueryItemsArgumentsBuilder {
    /// Sets the field `modes`.
    pub fn modes(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<::std::string::String>>) -> Self {
        self.0.put("modes", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomQueryItemsArguments`], which name a field in resolvers and selections.
pub mod custom_query_items_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `modes` of [`CustomQueryItemsArguments`](super::CustomQueryItemsArguments).
        pub Modes: super::CustomQueryItemsArguments, "modes";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_query::Items {
    type Arguments = CustomQueryItemsArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_query::Items {
    type Query = CustomQuery;
    type Arguments = CustomQueryItemsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_query::Items {}
impl ::cortenql_module::api::resolver::HasObjectValue for custom_query::Items {}

::cortenql_module::api::graphql_object! {
    /// The type `CustomMutation` of the schema.
    pub struct CustomMutation = "CustomMutation", CustomMutationBuilder;
}
impl CustomMutation {
    /// The field `save`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn save(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("save", ::std::option::Option::None)
    }
    /// Like [`save`](Self::save), but gives the failure if there was one.
    pub fn try_save(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("save", ::std::option::Option::None)
    }
    /// The field `relay`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn relay(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("relay", ::std::option::Option::None)
    }
    /// Like [`relay`](Self::relay), but gives the failure if there was one.
    pub fn try_relay(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("relay", ::std::option::Option::None)
    }
}
impl CustomMutationBuilder {
    /// Sets the field `save`.
    pub fn save(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("save", value.into_field());
        self
    }
    /// Sets the field `relay`.
    pub fn relay(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("relay", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::Mutation for CustomMutation {}
/// Markers for the fields of [`CustomMutation`], which name a field in resolvers and selections.
pub mod custom_mutation {
    ::cortenql_module::api::graphql_fields! {
        /// The field `save` of [`CustomMutation`](super::CustomMutation).
        pub Save: super::CustomMutation, "save" => ::std::option::Option<::std::string::String>;
        /// The field `relay` of [`CustomMutation`](super::CustomMutation).
        pub Relay: super::CustomMutation, "relay" => ::std::option::Option<::std::string::String>;
        /// The name of the object type, for selections.
        pub Typename: super::CustomMutation, "__typename";
    }
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomMutation.save`.")]
    pub struct CustomMutationSaveArguments = "CustomMutation_Save_Arguments", CustomMutationSaveArgumentsBuilder, arguments of "CustomMutation", "save";
}
impl CustomMutationSaveArguments {
    /// The value of `content`.
    pub fn content(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.read("content")
    }
}
impl CustomMutationSaveArgumentsBuilder {
    /// Sets the field `content`.
    pub fn content(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("content", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomMutationSaveArguments`], which name a field in resolvers and selections.
pub mod custom_mutation_save_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `content` of [`CustomMutationSaveArguments`](super::CustomMutationSaveArguments).
        pub Content: super::CustomMutationSaveArguments, "content";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_mutation::Save {
    type Arguments = CustomMutationSaveArguments;
    const IS_MUTATION: bool = true;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_mutation::Save {
    type Query = CustomQuery;
    type Arguments = CustomMutationSaveArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_mutation::Save {}
impl ::cortenql_module::api::resolver::MutationField for custom_mutation::Save {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `CustomMutation.relay`.")]
    pub struct CustomMutationRelayArguments = "CustomMutation_Relay_Arguments", CustomMutationRelayArgumentsBuilder, arguments of "CustomMutation", "relay";
}
impl CustomMutationRelayArguments {
    /// The value of `content`.
    pub fn content(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.read("content")
    }
}
impl CustomMutationRelayArgumentsBuilder {
    /// Sets the field `content`.
    pub fn content(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("content", value.into_field());
        self
    }
}
/// Markers for the fields of [`CustomMutationRelayArguments`], which name a field in resolvers and selections.
pub mod custom_mutation_relay_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `content` of [`CustomMutationRelayArguments`](super::CustomMutationRelayArguments).
        pub Content: super::CustomMutationRelayArguments, "content";
    }
}
impl ::cortenql_module::api::access_check::OwnField for custom_mutation::Relay {
    type Arguments = CustomMutationRelayArguments;
    const IS_MUTATION: bool = true;
}
impl ::cortenql_module::api::resolver::ResolverField for custom_mutation::Relay {
    type Query = CustomQuery;
    type Arguments = CustomMutationRelayArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for custom_mutation::Relay {}
impl ::cortenql_module::api::resolver::MutationField for custom_mutation::Relay {}

::cortenql_module::api::graphql_input! {
    /// The input type `InputWithDefaults` of the schema.
    pub struct InputWithDefaults = "InputWithDefaults", InputWithDefaultsBuilder;
}
impl InputWithDefaults {
    /// The value of `x`.
    pub fn x(&self) -> ::cortenql_module::api::Result<i32> {
        self.0.read("x")
    }
}
impl InputWithDefaultsBuilder {
    /// Sets the field `x`.
    pub fn x(mut self, value: impl ::cortenql_module::api::output_value::IntoField<i32>) -> Self {
        self.0.put("x", value.into_field());
        self
    }
}
/// Markers for the fields of [`InputWithDefaults`], which name a field in resolvers and selections.
pub mod input_with_defaults {
    ::cortenql_module::api::graphql_fields! {
        /// The field `x` of [`InputWithDefaults`](super::InputWithDefaults).
        pub X: super::InputWithDefaults, "x";
    }
}

::cortenql_module::api::graphql_input! {
    /// The input type `Choice` of the schema.
    pub struct Choice = "Choice", ChoiceBuilder;
}
impl Choice {
    /// The value of `text`.
    pub fn text(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("text")
    }
    /// The value of `number`.
    pub fn number(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("number")
    }
}
impl ChoiceBuilder {
    /// Sets the field `text`.
    pub fn text(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("text", value.into_field());
        self
    }
    /// Sets the field `number`.
    pub fn number(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("number", value.into_field());
        self
    }
}
/// Markers for the fields of [`Choice`], which name a field in resolvers and selections.
pub mod choice {
    ::cortenql_module::api::graphql_fields! {
        /// The field `text` of [`Choice`](super::Choice).
        pub Text: super::Choice, "text";
        /// The field `number` of [`Choice`](super::Choice).
        pub Number: super::Choice, "number";
    }
}

::cortenql_module::api::graphql_object! {
    /// The type `Parent` of the schema.
    pub struct Parent = "Parent", ParentBuilder;
}
impl Parent {
    /// The field `name`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("name", ::std::option::Option::None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn try_name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("name", ::std::option::Option::None)
    }
    /// The field `firstChild`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn first_child(&self) -> ::cortenql_module::api::Result<::std::option::Option<Child>> {
        self.0.read("firstChild", ::std::option::Option::None)
    }
    /// Like [`first_child`](Self::first_child), but gives the failure if there was one.
    pub fn try_first_child(&self) -> ::cortenql_module::api::Result<::std::option::Option<Child>> {
        self.0.try_read("firstChild", ::std::option::Option::None)
    }
    /// The field `secondChild`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn second_child(&self) -> ::cortenql_module::api::Result<::std::option::Option<Child>> {
        self.0.read("secondChild", ::std::option::Option::None)
    }
    /// Like [`second_child`](Self::second_child), but gives the failure if there was one.
    pub fn try_second_child(&self) -> ::cortenql_module::api::Result<::std::option::Option<Child>> {
        self.0.try_read("secondChild", ::std::option::Option::None)
    }
}
impl ParentBuilder {
    /// Sets the field `name`.
    pub fn name(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    /// Sets the field `firstChild`.
    pub fn first_child(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Child>>) -> Self {
        self.0.put("firstChild", value.into_field());
        self
    }
    /// Sets the field `secondChild`.
    pub fn second_child(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Child>>) -> Self {
        self.0.put("secondChild", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for Parent {}
/// Markers for the fields of [`Parent`], which name a field in resolvers and selections.
pub mod parent {
    ::cortenql_module::api::graphql_fields! {
        /// The field `name` of [`Parent`](super::Parent).
        pub Name: super::Parent, "name" => ::std::option::Option<::std::string::String>;
        /// The field `firstChild` of [`Parent`](super::Parent).
        pub FirstChild: super::Parent, "firstChild" => ::std::option::Option<super::Child>, composite super::Child;
        /// The field `secondChild` of [`Parent`](super::Parent).
        pub SecondChild: super::Parent, "secondChild" => ::std::option::Option<super::Child>, composite super::Child;
        /// The name of the object type, for selections.
        pub Typename: super::Parent, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for parent::Name {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for parent::FirstChild {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for parent::FirstChild {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for parent::FirstChild {}
impl ::cortenql_module::api::resolver::HasObjectValue for parent::FirstChild {}
impl ::cortenql_module::api::access_check::OwnField for parent::SecondChild {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for parent::SecondChild {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for parent::SecondChild {}
impl ::cortenql_module::api::resolver::HasObjectValue for parent::SecondChild {}

::cortenql_module::api::graphql_object! {
    /// The type `Child` of the schema.
    pub struct Child = "Child", ChildBuilder;
}
impl Child {
    /// The field `parent`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn parent(&self) -> ::cortenql_module::api::Result<::std::option::Option<Parent>> {
        self.0.read("parent", ::std::option::Option::None)
    }
    /// Like [`parent`](Self::parent), but gives the failure if there was one.
    pub fn try_parent(&self) -> ::cortenql_module::api::Result<::std::option::Option<Parent>> {
        self.0.try_read("parent", ::std::option::Option::None)
    }
    /// The field `parentName`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn parent_name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("parentName", ::std::option::Option::None)
    }
    /// Like [`parent_name`](Self::parent_name), but gives the failure if there was one.
    pub fn try_parent_name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("parentName", ::std::option::Option::None)
    }
}
impl ChildBuilder {
    /// Sets the field `parent`.
    pub fn parent(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Parent>>) -> Self {
        self.0.put("parent", value.into_field());
        self
    }
    /// Sets the field `parentName`.
    pub fn parent_name(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("parentName", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for Child {}
/// Markers for the fields of [`Child`], which name a field in resolvers and selections.
pub mod child {
    ::cortenql_module::api::graphql_fields! {
        /// The field `parent` of [`Child`](super::Child).
        pub Parent: super::Child, "parent" => ::std::option::Option<super::Parent>, composite super::Parent;
        /// The field `parentName` of [`Child`](super::Child).
        pub ParentName: super::Child, "parentName" => ::std::option::Option<::std::string::String>;
        /// The name of the object type, for selections.
        pub Typename: super::Child, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for child::Parent {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for child::ParentName {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for child::ParentName {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for child::ParentName {}
impl ::cortenql_module::api::resolver::HasObjectValue for child::ParentName {}

::cortenql_module::api::graphql_object! {
    /// The type `Item` of the schema.
    pub struct Item = "Item", ItemBuilder;
}
impl Item {
    /// The field `mode`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn mode(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("mode", ::std::option::Option::None)
    }
    /// Like [`mode`](Self::mode), but gives the failure if there was one.
    pub fn try_mode(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.try_read("mode", ::std::option::Option::None)
    }
    /// The field `value`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn value(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("value", ::std::option::Option::None)
    }
    /// Like [`value`](Self::value), but gives the failure if there was one.
    pub fn try_value(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("value", ::std::option::Option::None)
    }
}
impl ItemBuilder {
    /// Sets the field `mode`.
    pub fn mode(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("mode", value.into_field());
        self
    }
    /// Sets the field `value`.
    pub fn value(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("value", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for Item {}
/// Markers for the fields of [`Item`], which name a field in resolvers and selections.
pub mod item {
    ::cortenql_module::api::graphql_fields! {
        /// The field `mode` of [`Item`](super::Item).
        pub Mode: super::Item, "mode" => ::std::string::String;
        /// The field `value` of [`Item`](super::Item).
        pub Value: super::Item, "value" => ::std::option::Option<::std::string::String>;
        /// The name of the object type, for selections.
        pub Typename: super::Item, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for item::Mode {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for item::Value {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for item::Value {
    type Query = CustomQuery;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::BatchedField for item::Value {}
impl ::cortenql_module::api::resolver::HasObjectValue for item::Value {}

::cortenql_module::api::graphql_object! {
    #[cfg_attr(not(doctest), doc = "Information about pagination in a connection.")]
    #[cfg_attr(not(doctest), doc = "Part of the Relay Connection specification.")]
    pub struct PageInfo = "PageInfo", PageInfoBuilder;
}
impl PageInfo {
    #[cfg_attr(not(doctest), doc = "When paginating forwards, are there more items?")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn has_next_page(&self) -> ::cortenql_module::api::Result<::std::option::Option<bool>> {
        self.0.read("hasNextPage", ::std::option::Option::None)
    }
    /// Like [`has_next_page`](Self::has_next_page), but gives the failure if there was one.
    pub fn try_has_next_page(&self) -> ::cortenql_module::api::Result<bool> {
        self.0.try_read("hasNextPage", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "When paginating backwards, are there more items?")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn has_previous_page(&self) -> ::cortenql_module::api::Result<::std::option::Option<bool>> {
        self.0.read("hasPreviousPage", ::std::option::Option::None)
    }
    /// Like [`has_previous_page`](Self::has_previous_page), but gives the failure if there was one.
    pub fn try_has_previous_page(&self) -> ::cortenql_module::api::Result<bool> {
        self.0.try_read("hasPreviousPage", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "When paginating backwards, the cursor to continue.")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn start_cursor(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("startCursor", ::std::option::Option::None)
    }
    /// Like [`start_cursor`](Self::start_cursor), but gives the failure if there was one.
    pub fn try_start_cursor(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("startCursor", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "When paginating forwards, the cursor to continue.")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn end_cursor(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("endCursor", ::std::option::Option::None)
    }
    /// Like [`end_cursor`](Self::end_cursor), but gives the failure if there was one.
    pub fn try_end_cursor(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("endCursor", ::std::option::Option::None)
    }
}
impl PageInfoBuilder {
    /// Sets the field `hasNextPage`.
    pub fn has_next_page(mut self, value: impl ::cortenql_module::api::output_value::IntoField<bool>) -> Self {
        self.0.put("hasNextPage", value.into_field());
        self
    }
    /// Sets the field `hasPreviousPage`.
    pub fn has_previous_page(mut self, value: impl ::cortenql_module::api::output_value::IntoField<bool>) -> Self {
        self.0.put("hasPreviousPage", value.into_field());
        self
    }
    /// Sets the field `startCursor`.
    pub fn start_cursor(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("startCursor", value.into_field());
        self
    }
    /// Sets the field `endCursor`.
    pub fn end_cursor(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("endCursor", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for PageInfo {}
/// Markers for the fields of [`PageInfo`], which name a field in resolvers and selections.
pub mod page_info {
    ::cortenql_module::api::graphql_fields! {
        /// The field `hasNextPage` of [`PageInfo`](super::PageInfo).
        pub HasNextPage: super::PageInfo, "hasNextPage" => bool;
        /// The field `hasPreviousPage` of [`PageInfo`](super::PageInfo).
        pub HasPreviousPage: super::PageInfo, "hasPreviousPage" => bool;
        /// The field `startCursor` of [`PageInfo`](super::PageInfo).
        pub StartCursor: super::PageInfo, "startCursor" => ::std::option::Option<::std::string::String>;
        /// The field `endCursor` of [`PageInfo`](super::PageInfo).
        pub EndCursor: super::PageInfo, "endCursor" => ::std::option::Option<::std::string::String>;
        /// The name of the object type, for selections.
        pub Typename: super::PageInfo, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for page_info::HasNextPage {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for page_info::HasPreviousPage {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for page_info::StartCursor {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for page_info::EndCursor {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
