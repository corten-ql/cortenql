// Generated from the GraphQL schema. Do not edit.

::viaduct_tenant_api::graphql_object! {
    /// Is reached through `Query.statistics`.
    pub struct Statistics = "Statistics", StatisticsBuilder;
}
impl Statistics {
    pub fn latest_film(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read("latestFilm", None)
    }
    /// Like [`latest_film`](Self::latest_film), but gives the failure if there was one.
    pub fn latest_film_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read_or_throw("latestFilm", None)
    }
    pub fn film_count(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("filmCount", None)
    }
    /// Like [`film_count`](Self::film_count), but gives the failure if there was one.
    pub fn film_count_or_throw(&self) -> ::viaduct_tenant_api::Result<i32> {
        self.0.read_or_throw("filmCount", None)
    }
}
impl StatisticsBuilder {
    pub fn latest_film(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Film>>) -> Self {
        self.0.put("latestFilm", value.into_field());
        self
    }
    pub fn film_count(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<i32>) -> Self {
        self.0.put("filmCount", value.into_field());
        self
    }
}
/// The fields of [`Statistics`].
pub mod statistics {
    ::viaduct_tenant_api::graphql_fields! {
        pub LatestFilm: super::Statistics, "latestFilm" => Option<super::Film>, composite super::Film;
        pub FilmCount: super::Statistics, "filmCount" => i32;
        pub Typename: super::Statistics, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Statistics.latestFilm`.
    pub struct StatisticsLatestFilmArguments = "Statistics_LatestFilm_Arguments", StatisticsLatestFilmArgumentsBuilder, arguments of "Statistics", "latestFilm";
}
impl StatisticsLatestFilmArguments {
    pub fn episode(&self) -> ::viaduct_tenant_api::Result<Option<Episode>> {
        self.0.read("episode")
    }
}
impl StatisticsLatestFilmArgumentsBuilder {
    pub fn episode(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
}
/// The fields of [`StatisticsLatestFilmArguments`].
pub mod statistics_latest_film_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Episode: super::StatisticsLatestFilmArguments, "episode";
    }
}
impl ::viaduct_tenant_api::reflect::RootObjectField for statistics::LatestFilm {
    type Arguments = StatisticsLatestFilmArguments;
    const PATH: &'static [&'static str] = &["statistics", "latestFilm"];
}
impl ::viaduct_tenant_api::resolver::ResolverField for statistics::LatestFilm {
    type Query = Query;
    type Arguments = StatisticsLatestFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for statistics::LatestFilm {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for statistics::LatestFilm {}
impl ::viaduct_tenant_api::resolver::ResolverField for statistics::FilmCount {
    type Query = Query;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for statistics::FilmCount {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for statistics::FilmCount {}

::viaduct_tenant_api::graphql_object! {
    /// A film.
    ///
    /// It can have several characters.
    pub struct Film = "Film", FilmBuilder;
}
impl Film {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Film>>> {
        self.0.read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Film>> {
        self.0.read_or_throw("id", None)
    }
    /// Never empty.
    pub fn title(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("title", None)
    }
    /// Like [`title`](Self::title), but gives the failure if there was one.
    pub fn title_or_throw(&self) -> ::viaduct_tenant_api::Result<::std::string::String> {
        self.0.read_or_throw("title", None)
    }
    pub fn episode(&self) -> ::viaduct_tenant_api::Result<Option<Episode>> {
        self.0.read("episode", None)
    }
    /// Like [`episode`](Self::episode), but gives the failure if there was one.
    pub fn episode_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Episode>> {
        self.0.read_or_throw("episode", None)
    }
    pub fn director_id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Human>>> {
        self.0.read("directorId", None)
    }
    /// Like [`director_id`](Self::director_id), but gives the failure if there was one.
    pub fn director_id_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Human>>> {
        self.0.read_or_throw("directorId", None)
    }
    pub fn director(&self) -> ::viaduct_tenant_api::Result<Option<Human>> {
        self.0.read("director", None)
    }
    /// Like [`director`](Self::director), but gives the failure if there was one.
    pub fn director_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Human>> {
        self.0.read_or_throw("director", None)
    }
    pub fn characters(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Character>>> {
        self.0.read("characters", None)
    }
    /// Like [`characters`](Self::characters), but gives the failure if there was one.
    pub fn characters_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Character>>> {
        self.0.read_or_throw("characters", None)
    }
    /// The type of the characters.
    pub fn type_(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("type", None)
    }
    /// Like [`type_`](Self::type_), but gives the failure if there was one.
    pub fn type_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("type", None)
    }
    pub fn summary(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("summary", None)
    }
    /// Like [`summary`](Self::summary), but gives the failure if there was one.
    pub fn summary_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("summary", None)
    }
    pub fn rating(&self) -> ::viaduct_tenant_api::Result<Option<f64>> {
        self.0.read("rating", None)
    }
    /// Like [`rating`](Self::rating), but gives the failure if there was one.
    pub fn rating_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<f64>> {
        self.0.read_or_throw("rating", None)
    }
    pub fn notes(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BackingData<crate::tests::Notes>>> {
        self.0.read("notes", None)
    }
    /// Like [`notes`](Self::notes), but gives the failure if there was one.
    pub fn notes_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BackingData<crate::tests::Notes>>> {
        self.0.read_or_throw("notes", None)
    }
}
impl FilmBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::viaduct_tenant_api::global_id::GlobalID<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn title(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
    pub fn episode(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
    pub fn director_id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::global_id::GlobalID<Human>>>) -> Self {
        self.0.put("directorId", value.into_field());
        self
    }
    pub fn director(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Human>>) -> Self {
        self.0.put("director", value.into_field());
        self
    }
    pub fn characters(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Character>>>) -> Self {
        self.0.put("characters", value.into_field());
        self
    }
    pub fn type_(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("type", value.into_field());
        self
    }
    pub fn summary(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("summary", value.into_field());
        self
    }
    pub fn rating(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<f64>>) -> Self {
        self.0.put("rating", value.into_field());
        self
    }
    pub fn notes(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::BackingData<crate::tests::Notes>>>) -> Self {
        self.0.put("notes", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::NodeOutput for Film {}
impl ::viaduct_tenant_api::reflect::NodeObject for Film {}
impl ::viaduct_tenant_api::resolver::ResolverNode for Film {
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedNode for Film {}
/// The fields of [`Film`].
pub mod film {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::Film, "id" => ::viaduct_tenant_api::global_id::GlobalID<super::Film>;
        pub Title: super::Film, "title" => ::std::string::String;
        pub Episode: super::Film, "episode" => Option<super::Episode>;
        pub DirectorId: super::Film, "directorId" => Option<::viaduct_tenant_api::global_id::GlobalID<super::Human>>;
        pub Director: super::Film, "director" => Option<super::Human>, composite super::Human;
        pub Characters: super::Film, "characters" => Option<Vec<super::Character>>, composite super::Character;
        pub Type: super::Film, "type" => Option<::std::string::String>;
        pub Summary: super::Film, "summary" => Option<::std::string::String>;
        pub Rating: super::Film, "rating" => Option<f64>;
        pub Notes: super::Film, "notes" => Option<::viaduct_tenant_api::scalars::BackingData<crate::tests::Notes>>;
        pub Typename: super::Film, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Film.characters`.
    pub struct FilmCharactersArguments = "Film_Characters_Arguments", FilmCharactersArgumentsBuilder, arguments of "Film", "characters";
}
impl FilmCharactersArguments {
    pub fn limit(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("limit")
    }
}
impl FilmCharactersArgumentsBuilder {
    pub fn limit(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("limit", value.into_field());
        self
    }
}
/// The fields of [`FilmCharactersArguments`].
pub mod film_characters_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Limit: super::FilmCharactersArguments, "limit";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for film::Characters {
    type Query = Query;
    type Arguments = FilmCharactersArguments;
    const IS_SELECTIVE: bool = true;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for film::Characters {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for film::Characters {}
impl ::viaduct_tenant_api::resolver::SelectiveField for film::Characters {}
impl ::viaduct_tenant_api::resolver::ResolverField for film::Summary {
    type Query = Query;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for film::Summary {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for film::Summary {}
impl ::viaduct_tenant_api::resolver::ResolverField for film::Rating {
    type Query = Query;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::BatchedField for film::Rating {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for film::Rating {}

::viaduct_tenant_api::graphql_abstract! {
    pub enum Character = "Character" { Human, Droid }
}
impl ::viaduct_tenant_api::reflect::NodeOutput for Character {}
impl Character {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Character>>> {
        self.base().read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Character>> {
        self.base().read_or_throw("id", None)
    }
    pub fn name(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.base().read("name", None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn name_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.base().read_or_throw("name", None)
    }
}
/// The fields of [`Character`].
pub mod character {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::Character, "id" => ::viaduct_tenant_api::global_id::GlobalID<super::Character>;
        pub Name: super::Character, "name" => Option<::std::string::String>;
        pub Typename: super::Character, "__typename";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct Human = "Human", HumanBuilder;
}
impl Human {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Human>>> {
        self.0.read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Human>> {
        self.0.read_or_throw("id", None)
    }
    pub fn name(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("name", None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn name_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("name", None)
    }
    pub fn friends(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Character>>> {
        self.0.read("friends", None)
    }
    /// Like [`friends`](Self::friends), but gives the failure if there was one.
    pub fn friends_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Character>>> {
        self.0.read_or_throw("friends", None)
    }
    pub fn homeworld(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("homeworld", None)
    }
    /// Like [`homeworld`](Self::homeworld), but gives the failure if there was one.
    pub fn homeworld_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("homeworld", None)
    }
    pub fn scores(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Vec<i32>>>>> {
        self.0.read("scores", None)
    }
    /// Like [`scores`](Self::scores), but gives the failure if there was one.
    pub fn scores_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Vec<i32>>>>> {
        self.0.read_or_throw("scores", None)
    }
}
impl HumanBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::viaduct_tenant_api::global_id::GlobalID<Human>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn name(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    pub fn friends(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Character>>>) -> Self {
        self.0.put("friends", value.into_field());
        self
    }
    pub fn homeworld(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("homeworld", value.into_field());
        self
    }
    pub fn scores(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Option<Vec<i32>>>>>) -> Self {
        self.0.put("scores", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::NodeOutput for Human {}
impl ::viaduct_tenant_api::reflect::NodeObject for Human {}
impl ::viaduct_tenant_api::resolver::ResolverNode for Human {
    const IS_SELECTIVE: bool = true;
}
impl ::viaduct_tenant_api::resolver::BatchedNode for Human {}
impl ::viaduct_tenant_api::resolver::SelectiveNode for Human {}
/// The fields of [`Human`].
pub mod human {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::Human, "id" => ::viaduct_tenant_api::global_id::GlobalID<super::Human>;
        pub Name: super::Human, "name" => Option<::std::string::String>;
        pub Friends: super::Human, "friends" => Option<Vec<super::Character>>, composite super::Character;
        pub Homeworld: super::Human, "homeworld" => Option<::std::string::String>;
        pub Scores: super::Human, "scores" => Option<Vec<Option<Vec<i32>>>>;
        pub Typename: super::Human, "__typename";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct Droid = "Droid", DroidBuilder;
}
impl Droid {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Droid>>> {
        self.0.read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Droid>> {
        self.0.read_or_throw("id", None)
    }
    pub fn name(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("name", None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn name_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("name", None)
    }
    pub fn function(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("function", None)
    }
    /// Like [`function`](Self::function), but gives the failure if there was one.
    pub fn function_or_throw(&self) -> ::viaduct_tenant_api::Result<::std::string::String> {
        self.0.read_or_throw("function", None)
    }
}
impl DroidBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::viaduct_tenant_api::global_id::GlobalID<Droid>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn name(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    pub fn function(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("function", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::NodeOutput for Droid {}
impl ::viaduct_tenant_api::reflect::NodeObject for Droid {}
impl ::viaduct_tenant_api::resolver::ResolverNode for Droid {
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedNode for Droid {}
/// The fields of [`Droid`].
pub mod droid {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::Droid, "id" => ::viaduct_tenant_api::global_id::GlobalID<super::Droid>;
        pub Name: super::Droid, "name" => Option<::std::string::String>;
        pub Function: super::Droid, "function" => ::std::string::String;
        pub Typename: super::Droid, "__typename";
    }
}

::viaduct_tenant_api::graphql_abstract! {
    pub enum SearchResult = "SearchResult" { Film, Human, Droid }
}
/// The fields of [`SearchResult`].
pub mod search_result {
    ::viaduct_tenant_api::graphql_fields! {
        pub Typename: super::SearchResult, "__typename";
    }
}

::viaduct_tenant_api::graphql_enum! {
    pub enum Episode = "Episode" {
        /// Episode four.
        NewHope = "NEW_HOPE",
        Empire = "EMPIRE",
        Jedi = "JEDI",
    }
}

::viaduct_tenant_api::graphql_input! {
    pub struct SearchFilter = "SearchFilter", SearchFilterBuilder;
}
impl SearchFilter {
    pub fn text(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("text")
    }
    pub fn episode(&self) -> ::viaduct_tenant_api::Result<Option<Episode>> {
        self.0.read("episode")
    }
    pub fn ids(&self) -> ::viaduct_tenant_api::Result<Option<Vec<::viaduct_tenant_api::global_id::GlobalID<Character>>>> {
        self.0.read("ids")
    }
    pub fn nested(&self) -> ::viaduct_tenant_api::Result<Option<SearchFilter>> {
        self.0.read("nested")
    }
}
impl SearchFilterBuilder {
    pub fn text(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("text", value.into_field());
        self
    }
    pub fn episode(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
    pub fn ids(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<::viaduct_tenant_api::global_id::GlobalID<Character>>>>) -> Self {
        self.0.put("ids", value.into_field());
        self
    }
    pub fn nested(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<SearchFilter>>) -> Self {
        self.0.put("nested", value.into_field());
        self
    }
}
/// The fields of [`SearchFilter`].
pub mod search_filter {
    ::viaduct_tenant_api::graphql_fields! {
        pub Text: super::SearchFilter, "text";
        pub Episode: super::SearchFilter, "episode";
        pub Ids: super::SearchFilter, "ids";
        pub Nested: super::SearchFilter, "nested";
    }
}

::viaduct_tenant_api::graphql_input! {
    pub struct RenameFilmInput = "RenameFilmInput", RenameFilmInputBuilder;
}
impl RenameFilmInput {
    pub fn by_id(&self) -> ::viaduct_tenant_api::Result<Option<RenameById>> {
        self.0.read("byId")
    }
    pub fn title(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("title")
    }
}
impl RenameFilmInputBuilder {
    pub fn by_id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<RenameById>>) -> Self {
        self.0.put("byId", value.into_field());
        self
    }
    pub fn title(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
}
/// The fields of [`RenameFilmInput`].
pub mod rename_film_input {
    ::viaduct_tenant_api::graphql_fields! {
        pub ById: super::RenameFilmInput, "byId";
        pub Title: super::RenameFilmInput, "title";
    }
}

::viaduct_tenant_api::graphql_input! {
    pub struct RenameById = "RenameById", RenameByIdBuilder;
}
impl RenameById {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Film>> {
        self.0.read("id")
    }
    pub fn title(&self) -> ::viaduct_tenant_api::Result<::std::string::String> {
        self.0.read("title")
    }
}
impl RenameByIdBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::viaduct_tenant_api::global_id::GlobalID<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn title(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
}
/// The fields of [`RenameById`].
pub mod rename_by_id {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::RenameById, "id";
        pub Title: super::RenameById, "title";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct FilmConnection = "FilmConnection", FilmConnectionBuilder;
}
impl FilmConnection {
    pub fn edges(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<FilmEdge>>>> {
        self.0.read("edges", None)
    }
    /// Like [`edges`](Self::edges), but gives the failure if there was one.
    pub fn edges_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<FilmEdge>>>> {
        self.0.read_or_throw("edges", None)
    }
    pub fn page_info(&self) -> ::viaduct_tenant_api::Result<Option<PageInfo>> {
        self.0.read("pageInfo", None)
    }
    /// Like [`page_info`](Self::page_info), but gives the failure if there was one.
    pub fn page_info_or_throw(&self) -> ::viaduct_tenant_api::Result<PageInfo> {
        self.0.read_or_throw("pageInfo", None)
    }
}
impl FilmConnectionBuilder {
    pub fn edges(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Vec<Option<FilmEdge>>>>) -> Self {
        self.0.put("edges", value.into_field());
        self
    }
    pub fn page_info(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<PageInfo>) -> Self {
        self.0.put("pageInfo", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Connection for FilmConnection {
    type Edge = FilmEdge;
}
impl ::viaduct_tenant_api::connection::ConnectionBuilder for FilmConnectionBuilder {
    type Connection = FilmConnection;
    fn object_builder(&mut self) -> &mut ::viaduct_tenant_api::object_builder::ObjectBuilder<FilmConnection> {
        &mut self.0
    }
}
/// The fields of [`FilmConnection`].
pub mod film_connection {
    ::viaduct_tenant_api::graphql_fields! {
        pub Edges: super::FilmConnection, "edges" => Option<Vec<Option<super::FilmEdge>>>, composite super::FilmEdge;
        pub PageInfo: super::FilmConnection, "pageInfo" => super::PageInfo, composite super::PageInfo;
        pub Typename: super::FilmConnection, "__typename";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct FilmEdge = "FilmEdge", FilmEdgeBuilder;
}
impl FilmEdge {
    pub fn node(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read("node", None)
    }
    /// Like [`node`](Self::node), but gives the failure if there was one.
    pub fn node_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read_or_throw("node", None)
    }
    pub fn cursor(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("cursor", None)
    }
    /// Like [`cursor`](Self::cursor), but gives the failure if there was one.
    pub fn cursor_or_throw(&self) -> ::viaduct_tenant_api::Result<::std::string::String> {
        self.0.read_or_throw("cursor", None)
    }
}
impl FilmEdgeBuilder {
    pub fn node(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Film>>) -> Self {
        self.0.put("node", value.into_field());
        self
    }
    pub fn cursor(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("cursor", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Edge for FilmEdge {
    type Node = Film;
}
/// The fields of [`FilmEdge`].
pub mod film_edge {
    ::viaduct_tenant_api::graphql_fields! {
        pub Node: super::FilmEdge, "node" => Option<super::Film>, composite super::Film;
        pub Cursor: super::FilmEdge, "cursor" => ::std::string::String;
        pub Typename: super::FilmEdge, "__typename";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct Scalars = "Scalars", ScalarsBuilder;
}
impl Scalars {
    pub fn int(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("int", None)
    }
    /// Like [`int`](Self::int), but gives the failure if there was one.
    pub fn int_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read_or_throw("int", None)
    }
    pub fn short(&self) -> ::viaduct_tenant_api::Result<Option<i16>> {
        self.0.read("short", None)
    }
    /// Like [`short`](Self::short), but gives the failure if there was one.
    pub fn short_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<i16>> {
        self.0.read_or_throw("short", None)
    }
    pub fn byte(&self) -> ::viaduct_tenant_api::Result<Option<i8>> {
        self.0.read("byte", None)
    }
    /// Like [`byte`](Self::byte), but gives the failure if there was one.
    pub fn byte_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<i8>> {
        self.0.read_or_throw("byte", None)
    }
    pub fn long(&self) -> ::viaduct_tenant_api::Result<Option<i64>> {
        self.0.read("long", None)
    }
    /// Like [`long`](Self::long), but gives the failure if there was one.
    pub fn long_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<i64>> {
        self.0.read_or_throw("long", None)
    }
    pub fn float(&self) -> ::viaduct_tenant_api::Result<Option<f64>> {
        self.0.read("float", None)
    }
    /// Like [`float`](Self::float), but gives the failure if there was one.
    pub fn float_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<f64>> {
        self.0.read_or_throw("float", None)
    }
    pub fn boolean(&self) -> ::viaduct_tenant_api::Result<Option<bool>> {
        self.0.read("boolean", None)
    }
    /// Like [`boolean`](Self::boolean), but gives the failure if there was one.
    pub fn boolean_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<bool>> {
        self.0.read_or_throw("boolean", None)
    }
    pub fn string(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("string", None)
    }
    /// Like [`string`](Self::string), but gives the failure if there was one.
    pub fn string_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("string", None)
    }
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("id", None)
    }
    pub fn date(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::NaiveDate>> {
        self.0.read("date", None)
    }
    /// Like [`date`](Self::date), but gives the failure if there was one.
    pub fn date_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::NaiveDate>> {
        self.0.read_or_throw("date", None)
    }
    pub fn date_time(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::UtcDateTime>> {
        self.0.read("dateTime", None)
    }
    /// Like [`date_time`](Self::date_time), but gives the failure if there was one.
    pub fn date_time_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::UtcDateTime>> {
        self.0.read_or_throw("dateTime", None)
    }
    pub fn time(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::OffsetTime>> {
        self.0.read("time", None)
    }
    /// Like [`time`](Self::time), but gives the failure if there was one.
    pub fn time_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::OffsetTime>> {
        self.0.read_or_throw("time", None)
    }
    pub fn big_integer(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigInteger>> {
        self.0.read("bigInteger", None)
    }
    /// Like [`big_integer`](Self::big_integer), but gives the failure if there was one.
    pub fn big_integer_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigInteger>> {
        self.0.read_or_throw("bigInteger", None)
    }
    pub fn big_decimal(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigDecimal>> {
        self.0.read("bigDecimal", None)
    }
    /// Like [`big_decimal`](Self::big_decimal), but gives the failure if there was one.
    pub fn big_decimal_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigDecimal>> {
        self.0.read_or_throw("bigDecimal", None)
    }
    pub fn json(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::JsonValue>> {
        self.0.read("json", None)
    }
    /// Like [`json`](Self::json), but gives the failure if there was one.
    pub fn json_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::JsonValue>> {
        self.0.read_or_throw("json", None)
    }
}
impl ScalarsBuilder {
    pub fn int(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("int", value.into_field());
        self
    }
    pub fn short(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i16>>) -> Self {
        self.0.put("short", value.into_field());
        self
    }
    pub fn byte(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i8>>) -> Self {
        self.0.put("byte", value.into_field());
        self
    }
    pub fn long(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i64>>) -> Self {
        self.0.put("long", value.into_field());
        self
    }
    pub fn float(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<f64>>) -> Self {
        self.0.put("float", value.into_field());
        self
    }
    pub fn boolean(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<bool>>) -> Self {
        self.0.put("boolean", value.into_field());
        self
    }
    pub fn string(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("string", value.into_field());
        self
    }
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn date(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::NaiveDate>>) -> Self {
        self.0.put("date", value.into_field());
        self
    }
    pub fn date_time(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::UtcDateTime>>) -> Self {
        self.0.put("dateTime", value.into_field());
        self
    }
    pub fn time(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::OffsetTime>>) -> Self {
        self.0.put("time", value.into_field());
        self
    }
    pub fn big_integer(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::BigInteger>>) -> Self {
        self.0.put("bigInteger", value.into_field());
        self
    }
    pub fn big_decimal(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::BigDecimal>>) -> Self {
        self.0.put("bigDecimal", value.into_field());
        self
    }
    pub fn json(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::JsonValue>>) -> Self {
        self.0.put("json", value.into_field());
        self
    }
}
/// The fields of [`Scalars`].
pub mod scalars {
    ::viaduct_tenant_api::graphql_fields! {
        pub Int: super::Scalars, "int" => Option<i32>;
        pub Short: super::Scalars, "short" => Option<i16>;
        pub Byte: super::Scalars, "byte" => Option<i8>;
        pub Long: super::Scalars, "long" => Option<i64>;
        pub Float: super::Scalars, "float" => Option<f64>;
        pub Boolean: super::Scalars, "boolean" => Option<bool>;
        pub String: super::Scalars, "string" => Option<::std::string::String>;
        pub Id: super::Scalars, "id" => Option<::std::string::String>;
        pub Date: super::Scalars, "date" => Option<::viaduct_tenant_api::scalars::NaiveDate>;
        pub DateTime: super::Scalars, "dateTime" => Option<::viaduct_tenant_api::scalars::UtcDateTime>;
        pub Time: super::Scalars, "time" => Option<::viaduct_tenant_api::scalars::OffsetTime>;
        pub BigInteger: super::Scalars, "bigInteger" => Option<::viaduct_tenant_api::scalars::BigInteger>;
        pub BigDecimal: super::Scalars, "bigDecimal" => Option<::viaduct_tenant_api::scalars::BigDecimal>;
        pub Json: super::Scalars, "json" => Option<::viaduct_tenant_api::scalars::JsonValue>;
        pub Typename: super::Scalars, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    pub struct ScalarsInput = "ScalarsInput", ScalarsInputBuilder;
}
impl ScalarsInput {
    pub fn int(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("int")
    }
    pub fn short(&self) -> ::viaduct_tenant_api::Result<Option<i16>> {
        self.0.read("short")
    }
    pub fn byte(&self) -> ::viaduct_tenant_api::Result<Option<i8>> {
        self.0.read("byte")
    }
    pub fn long(&self) -> ::viaduct_tenant_api::Result<Option<i64>> {
        self.0.read("long")
    }
    pub fn float(&self) -> ::viaduct_tenant_api::Result<Option<f64>> {
        self.0.read("float")
    }
    pub fn boolean(&self) -> ::viaduct_tenant_api::Result<Option<bool>> {
        self.0.read("boolean")
    }
    pub fn string(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("string")
    }
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("id")
    }
    pub fn date(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::NaiveDate>> {
        self.0.read("date")
    }
    pub fn date_time(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::UtcDateTime>> {
        self.0.read("dateTime")
    }
    pub fn time(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::OffsetTime>> {
        self.0.read("time")
    }
    pub fn big_integer(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigInteger>> {
        self.0.read("bigInteger")
    }
    pub fn big_decimal(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::BigDecimal>> {
        self.0.read("bigDecimal")
    }
    pub fn json(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::scalars::JsonValue>> {
        self.0.read("json")
    }
}
impl ScalarsInputBuilder {
    pub fn int(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("int", value.into_field());
        self
    }
    pub fn short(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i16>>) -> Self {
        self.0.put("short", value.into_field());
        self
    }
    pub fn byte(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i8>>) -> Self {
        self.0.put("byte", value.into_field());
        self
    }
    pub fn long(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i64>>) -> Self {
        self.0.put("long", value.into_field());
        self
    }
    pub fn float(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<f64>>) -> Self {
        self.0.put("float", value.into_field());
        self
    }
    pub fn boolean(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<bool>>) -> Self {
        self.0.put("boolean", value.into_field());
        self
    }
    pub fn string(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("string", value.into_field());
        self
    }
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    pub fn date(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::NaiveDate>>) -> Self {
        self.0.put("date", value.into_field());
        self
    }
    pub fn date_time(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::UtcDateTime>>) -> Self {
        self.0.put("dateTime", value.into_field());
        self
    }
    pub fn time(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::OffsetTime>>) -> Self {
        self.0.put("time", value.into_field());
        self
    }
    pub fn big_integer(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::BigInteger>>) -> Self {
        self.0.put("bigInteger", value.into_field());
        self
    }
    pub fn big_decimal(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::BigDecimal>>) -> Self {
        self.0.put("bigDecimal", value.into_field());
        self
    }
    pub fn json(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::viaduct_tenant_api::scalars::JsonValue>>) -> Self {
        self.0.put("json", value.into_field());
        self
    }
}
/// The fields of [`ScalarsInput`].
pub mod scalars_input {
    ::viaduct_tenant_api::graphql_fields! {
        pub Int: super::ScalarsInput, "int";
        pub Short: super::ScalarsInput, "short";
        pub Byte: super::ScalarsInput, "byte";
        pub Long: super::ScalarsInput, "long";
        pub Float: super::ScalarsInput, "float";
        pub Boolean: super::ScalarsInput, "boolean";
        pub String: super::ScalarsInput, "string";
        pub Id: super::ScalarsInput, "id";
        pub Date: super::ScalarsInput, "date";
        pub DateTime: super::ScalarsInput, "dateTime";
        pub Time: super::ScalarsInput, "time";
        pub BigInteger: super::ScalarsInput, "bigInteger";
        pub BigDecimal: super::ScalarsInput, "bigDecimal";
        pub Json: super::ScalarsInput, "json";
    }
}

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
    pub fn start_cursor(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("startCursor", None)
    }
    /// Like [`start_cursor`](Self::start_cursor), but gives the failure if there was one.
    pub fn start_cursor_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read_or_throw("startCursor", None)
    }
    /// When paginating forwards, the cursor to continue.
    pub fn end_cursor(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("endCursor", None)
    }
    /// Like [`end_cursor`](Self::end_cursor), but gives the failure if there was one.
    pub fn end_cursor_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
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
    pub fn start_cursor(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("startCursor", value.into_field());
        self
    }
    pub fn end_cursor(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("endCursor", value.into_field());
        self
    }
}
/// The fields of [`PageInfo`].
pub mod page_info {
    ::viaduct_tenant_api::graphql_fields! {
        pub HasNextPage: super::PageInfo, "hasNextPage" => bool;
        pub HasPreviousPage: super::PageInfo, "hasPreviousPage" => bool;
        pub StartCursor: super::PageInfo, "startCursor" => Option<::std::string::String>;
        pub EndCursor: super::PageInfo, "endCursor" => Option<::std::string::String>;
        pub Typename: super::PageInfo, "__typename";
    }
}

::viaduct_tenant_api::graphql_abstract! {
    pub enum Node = "Node" { Film, Human, Droid }
}
impl ::viaduct_tenant_api::reflect::NodeOutput for Node {}
impl Node {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<Option<::viaduct_tenant_api::global_id::GlobalID<Node>>> {
        self.base().read("id", None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn id_or_throw(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Node>> {
        self.base().read_or_throw("id", None)
    }
}
/// The fields of [`Node`].
pub mod node {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::Node, "id" => ::viaduct_tenant_api::global_id::GlobalID<super::Node>;
        pub Typename: super::Node, "__typename";
    }
}

::viaduct_tenant_api::graphql_object! {
    pub struct Query = "Query", QueryBuilder;
}
impl Query {
    pub fn film(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read("film", None)
    }
    /// Like [`film`](Self::film), but gives the failure if there was one.
    pub fn film_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read_or_throw("film", None)
    }
    pub fn films(&self) -> ::viaduct_tenant_api::Result<Option<FilmConnection>> {
        self.0.read("films", None)
    }
    /// Like [`films`](Self::films), but gives the failure if there was one.
    pub fn films_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<FilmConnection>> {
        self.0.read_or_throw("films", None)
    }
    pub fn search(&self) -> ::viaduct_tenant_api::Result<Option<Vec<SearchResult>>> {
        self.0.read("search", None)
    }
    /// Like [`search`](Self::search), but gives the failure if there was one.
    pub fn search_or_throw(&self) -> ::viaduct_tenant_api::Result<Vec<SearchResult>> {
        self.0.read_or_throw("search", None)
    }
    pub fn heroes(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Character>>>> {
        self.0.read("heroes", None)
    }
    /// Like [`heroes`](Self::heroes), but gives the failure if there was one.
    pub fn heroes_or_throw(&self) -> ::viaduct_tenant_api::Result<Vec<Option<Character>>> {
        self.0.read_or_throw("heroes", None)
    }
    pub fn statistics(&self) -> ::viaduct_tenant_api::Result<Option<Statistics>> {
        self.0.read("statistics", None)
    }
    /// Like [`statistics`](Self::statistics), but gives the failure if there was one.
    pub fn statistics_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Statistics>> {
        self.0.read_or_throw("statistics", None)
    }
    pub fn echo(&self) -> ::viaduct_tenant_api::Result<Option<Scalars>> {
        self.0.read("echo", None)
    }
    /// Like [`echo`](Self::echo), but gives the failure if there was one.
    pub fn echo_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Scalars>> {
        self.0.read_or_throw("echo", None)
    }
    /// Fetches an object given its ID
    pub fn node(&self) -> ::viaduct_tenant_api::Result<Option<Node>> {
        self.0.read("node", None)
    }
    /// Like [`node`](Self::node), but gives the failure if there was one.
    pub fn node_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Node>> {
        self.0.read_or_throw("node", None)
    }
    /// Fetches objects given their IDs
    pub fn nodes(&self) -> ::viaduct_tenant_api::Result<Option<Vec<Option<Node>>>> {
        self.0.read("nodes", None)
    }
    /// Like [`nodes`](Self::nodes), but gives the failure if there was one.
    pub fn nodes_or_throw(&self) -> ::viaduct_tenant_api::Result<Vec<Option<Node>>> {
        self.0.read_or_throw("nodes", None)
    }
}
impl QueryBuilder {
    pub fn film(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Film>>) -> Self {
        self.0.put("film", value.into_field());
        self
    }
    pub fn films(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<FilmConnection>>) -> Self {
        self.0.put("films", value.into_field());
        self
    }
    pub fn search(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<SearchResult>>) -> Self {
        self.0.put("search", value.into_field());
        self
    }
    pub fn heroes(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<Option<Character>>>) -> Self {
        self.0.put("heroes", value.into_field());
        self
    }
    pub fn statistics(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Statistics>>) -> Self {
        self.0.put("statistics", value.into_field());
        self
    }
    pub fn echo(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Scalars>>) -> Self {
        self.0.put("echo", value.into_field());
        self
    }
    pub fn node(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Node>>) -> Self {
        self.0.put("node", value.into_field());
        self
    }
    pub fn nodes(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<Option<Node>>>) -> Self {
        self.0.put("nodes", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Query for Query {}
/// The fields of [`Query`].
pub mod query {
    ::viaduct_tenant_api::graphql_fields! {
        pub Film: super::Query, "film" => Option<super::Film>, composite super::Film;
        pub Films: super::Query, "films" => Option<super::FilmConnection>, composite super::FilmConnection;
        pub Search: super::Query, "search" => Vec<super::SearchResult>, composite super::SearchResult;
        pub Heroes: super::Query, "heroes" => Vec<Option<super::Character>>, composite super::Character;
        pub Statistics: super::Query, "statistics" => Option<super::Statistics>, composite super::Statistics;
        pub Echo: super::Query, "echo" => Option<super::Scalars>, composite super::Scalars;
        pub Node: super::Query, "node" => Option<super::Node>, composite super::Node;
        pub Nodes: super::Query, "nodes" => Vec<Option<super::Node>>, composite super::Node;
        pub Typename: super::Query, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.film`.
    pub struct QueryFilmArguments = "Query_Film_Arguments", QueryFilmArgumentsBuilder, arguments of "Query", "film";
}
impl QueryFilmArguments {
    pub fn id(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::global_id::GlobalID<Film>> {
        self.0.read("id")
    }
}
impl QueryFilmArgumentsBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::viaduct_tenant_api::global_id::GlobalID<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
}
/// The fields of [`QueryFilmArguments`].
pub mod query_film_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::QueryFilmArguments, "id";
    }
}
impl ::viaduct_tenant_api::reflect::RootObjectField for query::Film {
    type Arguments = QueryFilmArguments;
    const PATH: &'static [&'static str] = &["film"];
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Film {
    type Query = Query;
    type Arguments = QueryFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Film {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Film {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.films`.
    pub struct QueryFilmsArguments = "Query_Films_Arguments", QueryFilmsArgumentsBuilder, arguments of "Query", "films";
}
impl QueryFilmsArguments {
    pub fn first(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("first")
    }
    pub fn after(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("after")
    }
    pub fn last(&self) -> ::viaduct_tenant_api::Result<Option<i32>> {
        self.0.read("last")
    }
    pub fn before(&self) -> ::viaduct_tenant_api::Result<Option<::std::string::String>> {
        self.0.read("before")
    }
}
impl QueryFilmsArgumentsBuilder {
    pub fn first(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("first", value.into_field());
        self
    }
    pub fn after(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("after", value.into_field());
        self
    }
    pub fn last(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<i32>>) -> Self {
        self.0.put("last", value.into_field());
        self
    }
    pub fn before(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<::std::string::String>>) -> Self {
        self.0.put("before", value.into_field());
        self
    }
}
/// The fields of [`QueryFilmsArguments`].
pub mod query_films_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub First: super::QueryFilmsArguments, "first";
        pub After: super::QueryFilmsArguments, "after";
        pub Last: super::QueryFilmsArguments, "last";
        pub Before: super::QueryFilmsArguments, "before";
    }
}
impl ::viaduct_tenant_api::input::ConnectionArguments for QueryFilmsArguments {
    fn paging(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::input::Paging> {
        Ok(::viaduct_tenant_api::input::Paging::Multidirectional {
            first: self.first()?,
            after: self.after()?,
            last: self.last()?,
            before: self.before()?,
        })
    }
}
impl ::viaduct_tenant_api::reflect::RootObjectField for query::Films {
    type Arguments = QueryFilmsArguments;
    const PATH: &'static [&'static str] = &["films"];
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Films {
    type Query = Query;
    type Arguments = QueryFilmsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Films {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Films {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.search`.
    pub struct QuerySearchArguments = "Query_Search_Arguments", QuerySearchArgumentsBuilder, arguments of "Query", "search";
}
impl QuerySearchArguments {
    pub fn filter(&self) -> ::viaduct_tenant_api::Result<SearchFilter> {
        self.0.read("filter")
    }
    pub fn limit(&self) -> ::viaduct_tenant_api::Result<i32> {
        self.0.read("limit")
    }
}
impl QuerySearchArgumentsBuilder {
    pub fn filter(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<SearchFilter>) -> Self {
        self.0.put("filter", value.into_field());
        self
    }
    pub fn limit(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<i32>) -> Self {
        self.0.put("limit", value.into_field());
        self
    }
}
/// The fields of [`QuerySearchArguments`].
pub mod query_search_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Filter: super::QuerySearchArguments, "filter";
        pub Limit: super::QuerySearchArguments, "limit";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Search {
    type Query = Query;
    type Arguments = QuerySearchArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Search {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Search {}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Heroes {
    type Query = Query;
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Heroes {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Heroes {}
impl ::viaduct_tenant_api::reflect::RootObjectField for query::Statistics {
    type Arguments = ::viaduct_tenant_api::input::NoArguments;
    const PATH: &'static [&'static str] = &["statistics"];
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.echo`.
    pub struct QueryEchoArguments = "Query_Echo_Arguments", QueryEchoArgumentsBuilder, arguments of "Query", "echo";
}
impl QueryEchoArguments {
    pub fn scalars(&self) -> ::viaduct_tenant_api::Result<Option<ScalarsInput>> {
        self.0.read("scalars")
    }
}
impl QueryEchoArgumentsBuilder {
    pub fn scalars(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<ScalarsInput>>) -> Self {
        self.0.put("scalars", value.into_field());
        self
    }
}
/// The fields of [`QueryEchoArguments`].
pub mod query_echo_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Scalars: super::QueryEchoArguments, "scalars";
    }
}
impl ::viaduct_tenant_api::reflect::RootObjectField for query::Echo {
    type Arguments = QueryEchoArguments;
    const PATH: &'static [&'static str] = &["echo"];
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Echo {
    type Query = Query;
    type Arguments = QueryEchoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Echo {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Echo {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.node`.
    pub struct QueryNodeArguments = "Query_Node_Arguments", QueryNodeArgumentsBuilder, arguments of "Query", "node";
}
impl QueryNodeArguments {
    /// The ID of an object
    pub fn id(&self) -> ::viaduct_tenant_api::Result<::std::string::String> {
        self.0.read("id")
    }
}
impl QueryNodeArgumentsBuilder {
    pub fn id(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
}
/// The fields of [`QueryNodeArguments`].
pub mod query_node_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Id: super::QueryNodeArguments, "id";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Node {
    type Query = Query;
    type Arguments = QueryNodeArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Node {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Node {}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Query.nodes`.
    pub struct QueryNodesArguments = "Query_Nodes_Arguments", QueryNodesArgumentsBuilder, arguments of "Query", "nodes";
}
impl QueryNodesArguments {
    /// The IDs of objects
    pub fn ids(&self) -> ::viaduct_tenant_api::Result<Vec<::std::string::String>> {
        self.0.read("ids")
    }
}
impl QueryNodesArgumentsBuilder {
    pub fn ids(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Vec<::std::string::String>>) -> Self {
        self.0.put("ids", value.into_field());
        self
    }
}
/// The fields of [`QueryNodesArguments`].
pub mod query_nodes_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Ids: super::QueryNodesArguments, "ids";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for query::Nodes {
    type Query = Query;
    type Arguments = QueryNodesArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for query::Nodes {}
impl ::viaduct_tenant_api::resolver::HasObjectValue for query::Nodes {}

::viaduct_tenant_api::graphql_object! {
    pub struct Mutation = "Mutation", MutationBuilder;
}
impl Mutation {
    pub fn rename_film(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read("renameFilm", None)
    }
    /// Like [`rename_film`](Self::rename_film), but gives the failure if there was one.
    pub fn rename_film_or_throw(&self) -> ::viaduct_tenant_api::Result<Option<Film>> {
        self.0.read_or_throw("renameFilm", None)
    }
}
impl MutationBuilder {
    pub fn rename_film(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<Option<Film>>) -> Self {
        self.0.put("renameFilm", value.into_field());
        self
    }
}
impl ::viaduct_tenant_api::reflect::Mutation for Mutation {}
/// The fields of [`Mutation`].
pub mod mutation {
    ::viaduct_tenant_api::graphql_fields! {
        pub RenameFilm: super::Mutation, "renameFilm" => Option<super::Film>, composite super::Film;
        pub Typename: super::Mutation, "__typename";
    }
}

::viaduct_tenant_api::graphql_input! {
    /// The arguments of `Mutation.renameFilm`.
    pub struct MutationRenameFilmArguments = "Mutation_RenameFilm_Arguments", MutationRenameFilmArgumentsBuilder, arguments of "Mutation", "renameFilm";
}
impl MutationRenameFilmArguments {
    pub fn input(&self) -> ::viaduct_tenant_api::Result<RenameFilmInput> {
        self.0.read("input")
    }
}
impl MutationRenameFilmArgumentsBuilder {
    pub fn input(mut self, value: impl ::viaduct_tenant_api::output_value::IntoField<RenameFilmInput>) -> Self {
        self.0.put("input", value.into_field());
        self
    }
}
/// The fields of [`MutationRenameFilmArguments`].
pub mod mutation_rename_film_arguments {
    ::viaduct_tenant_api::graphql_fields! {
        pub Input: super::MutationRenameFilmArguments, "input";
    }
}
impl ::viaduct_tenant_api::resolver::ResolverField for mutation::RenameFilm {
    type Query = Query;
    type Arguments = MutationRenameFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::viaduct_tenant_api::resolver::UnbatchedField for mutation::RenameFilm {}
impl ::viaduct_tenant_api::resolver::MutationField for mutation::RenameFilm {}
