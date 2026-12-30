// Generated from the GraphQL schema. Do not edit.

::cortenql_module::api::graphql_object! {
    #[cfg_attr(not(doctest), doc = "Is reached through `Query.statistics`.")]
    pub struct Statistics = "Statistics", StatisticsBuilder;
}
impl Statistics {
    /// The field `latestFilm`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn latest_film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.read("latestFilm", ::std::option::Option::None)
    }
    /// Like [`latest_film`](Self::latest_film), but gives the failure if there was one.
    pub fn try_latest_film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.try_read("latestFilm", ::std::option::Option::None)
    }
    /// The field `filmCount`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn film_count(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("filmCount", ::std::option::Option::None)
    }
    /// Like [`film_count`](Self::film_count), but gives the failure if there was one.
    pub fn try_film_count(&self) -> ::cortenql_module::api::Result<i32> {
        self.0.try_read("filmCount", ::std::option::Option::None)
    }
}
impl StatisticsBuilder {
    /// Sets the field `latestFilm`.
    pub fn latest_film(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Film>>) -> Self {
        self.0.put("latestFilm", value.into_field());
        self
    }
    /// Sets the field `filmCount`.
    pub fn film_count(mut self, value: impl ::cortenql_module::api::output_value::IntoField<i32>) -> Self {
        self.0.put("filmCount", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for Statistics {}
/// Markers for the fields of [`Statistics`], which name a field in resolvers and selections.
pub mod statistics {
    ::cortenql_module::api::graphql_fields! {
        /// The field `latestFilm` of [`Statistics`](super::Statistics).
        pub LatestFilm: super::Statistics, "latestFilm" => ::std::option::Option<super::Film>, composite super::Film;
        /// The field `filmCount` of [`Statistics`](super::Statistics).
        pub FilmCount: super::Statistics, "filmCount" => i32;
        /// The name of the object type, for selections.
        pub Typename: super::Statistics, "__typename";
    }
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Statistics.latestFilm`.")]
    pub struct StatisticsLatestFilmArguments = "Statistics_LatestFilm_Arguments", StatisticsLatestFilmArgumentsBuilder, arguments of "Statistics", "latestFilm";
}
impl StatisticsLatestFilmArguments {
    /// The value of `episode`.
    pub fn episode(&self) -> ::cortenql_module::api::Result<::std::option::Option<Episode>> {
        self.0.read("episode")
    }
}
impl StatisticsLatestFilmArgumentsBuilder {
    /// Sets the field `episode`.
    pub fn episode(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
}
/// Markers for the fields of [`StatisticsLatestFilmArguments`], which name a field in resolvers and selections.
pub mod statistics_latest_film_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `episode` of [`StatisticsLatestFilmArguments`](super::StatisticsLatestFilmArguments).
        pub Episode: super::StatisticsLatestFilmArguments, "episode";
    }
}
impl ::cortenql_module::api::reflect::RootObjectField for statistics::LatestFilm {
    type Arguments = StatisticsLatestFilmArguments;
    const PATH: &'static [&'static str] = &["statistics", "latestFilm"];
}
impl ::cortenql_module::api::access_check::OwnField for statistics::LatestFilm {
    type Arguments = StatisticsLatestFilmArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for statistics::LatestFilm {
    type Query = Query;
    type Arguments = StatisticsLatestFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for statistics::LatestFilm {}
impl ::cortenql_module::api::resolver::HasObjectValue for statistics::LatestFilm {}
impl ::cortenql_module::api::access_check::OwnField for statistics::FilmCount {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for statistics::FilmCount {
    type Query = Query;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for statistics::FilmCount {}
impl ::cortenql_module::api::resolver::HasObjectValue for statistics::FilmCount {}

::cortenql_module::api::graphql_object! {
    #[cfg_attr(not(doctest), doc = "A film.")]
    #[cfg_attr(not(doctest), doc = "")]
    #[cfg_attr(not(doctest), doc = "It can have several characters.")]
    pub struct Film = "Film", FilmBuilder;
}
impl Film {
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Film>>> {
        self.0.read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Film>> {
        self.0.try_read("id", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "Never empty.")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn title(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("title", ::std::option::Option::None)
    }
    /// Like [`title`](Self::title), but gives the failure if there was one.
    pub fn try_title(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.try_read("title", ::std::option::Option::None)
    }
    /// The field `episode`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn episode(&self) -> ::cortenql_module::api::Result<::std::option::Option<Episode>> {
        self.0.read("episode", ::std::option::Option::None)
    }
    /// Like [`episode`](Self::episode), but gives the failure if there was one.
    pub fn try_episode(&self) -> ::cortenql_module::api::Result<::std::option::Option<Episode>> {
        self.0.try_read("episode", ::std::option::Option::None)
    }
    /// The field `directorId`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn director_id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Human>>> {
        self.0.read("directorId", ::std::option::Option::None)
    }
    /// Like [`director_id`](Self::director_id), but gives the failure if there was one.
    pub fn try_director_id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Human>>> {
        self.0.try_read("directorId", ::std::option::Option::None)
    }
    /// The field `director`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn director(&self) -> ::cortenql_module::api::Result<::std::option::Option<Human>> {
        self.0.read("director", ::std::option::Option::None)
    }
    /// Like [`director`](Self::director), but gives the failure if there was one.
    pub fn try_director(&self) -> ::cortenql_module::api::Result<::std::option::Option<Human>> {
        self.0.try_read("director", ::std::option::Option::None)
    }
    /// The field `characters`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn characters(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Character>>> {
        self.0.read("characters", ::std::option::Option::None)
    }
    /// Like [`characters`](Self::characters), but gives the failure if there was one.
    pub fn try_characters(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Character>>> {
        self.0.try_read("characters", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "The type of the characters.")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn type_(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("type", ::std::option::Option::None)
    }
    /// Like [`type_`](Self::type_), but gives the failure if there was one.
    pub fn try_type(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("type", ::std::option::Option::None)
    }
    /// The field `summary`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn summary(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("summary", ::std::option::Option::None)
    }
    /// Like [`summary`](Self::summary), but gives the failure if there was one.
    pub fn try_summary(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("summary", ::std::option::Option::None)
    }
    /// The field `rating`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn rating(&self) -> ::cortenql_module::api::Result<::std::option::Option<f64>> {
        self.0.read("rating", ::std::option::Option::None)
    }
    /// Like [`rating`](Self::rating), but gives the failure if there was one.
    pub fn try_rating(&self) -> ::cortenql_module::api::Result<::std::option::Option<f64>> {
        self.0.try_read("rating", ::std::option::Option::None)
    }
    /// The field `notes`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn notes(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>> {
        self.0.read("notes", ::std::option::Option::None)
    }
    /// Like [`notes`](Self::notes), but gives the failure if there was one.
    pub fn try_notes(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>> {
        self.0.try_read("notes", ::std::option::Option::None)
    }
    /// The field `sources`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn sources(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>> {
        self.0.read("sources", ::std::option::Option::None)
    }
    /// Like [`sources`](Self::sources), but gives the failure if there was one.
    pub fn try_sources(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>> {
        self.0.try_read("sources", ::std::option::Option::None)
    }
}
impl FilmBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::global_id::GlobalId<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `title`.
    pub fn title(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
    /// Sets the field `episode`.
    pub fn episode(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
    /// Sets the field `directorId`.
    pub fn director_id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Human>>>) -> Self {
        self.0.put("directorId", value.into_field());
        self
    }
    /// Sets the field `director`.
    pub fn director(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Human>>) -> Self {
        self.0.put("director", value.into_field());
        self
    }
    /// Sets the field `characters`.
    pub fn characters(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<Character>>>) -> Self {
        self.0.put("characters", value.into_field());
        self
    }
    /// Sets the field `type`.
    pub fn type_(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("type", value.into_field());
        self
    }
    /// Sets the field `summary`.
    pub fn summary(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("summary", value.into_field());
        self
    }
    /// Sets the field `rating`.
    pub fn rating(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<f64>>) -> Self {
        self.0.put("rating", value.into_field());
        self
    }
    /// Sets the field `notes`.
    pub fn notes(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>>) -> Self {
        self.0.put("notes", value.into_field());
        self
    }
    /// Sets the field `sources`.
    pub fn sources(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>) -> Self {
        self.0.put("sources", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::NodeOutput for Film {}
impl ::cortenql_module::api::reflect::NodeObject for Film {}
impl ::cortenql_module::api::resolver::ResolverNode for Film {
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedNode for Film {}
impl ::cortenql_module::api::access_check::OwnType for Film {}
/// Markers for the fields of [`Film`], which name a field in resolvers and selections.
pub mod film {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`Film`](super::Film).
        pub Id: super::Film, "id" => ::cortenql_module::api::global_id::GlobalId<super::Film>;
        /// The field `title` of [`Film`](super::Film).
        pub Title: super::Film, "title" => ::std::string::String;
        /// The field `episode` of [`Film`](super::Film).
        pub Episode: super::Film, "episode" => ::std::option::Option<super::Episode>;
        /// The field `directorId` of [`Film`](super::Film).
        pub DirectorId: super::Film, "directorId" => ::std::option::Option<::cortenql_module::api::global_id::GlobalId<super::Human>>;
        /// The field `director` of [`Film`](super::Film).
        pub Director: super::Film, "director" => ::std::option::Option<super::Human>, composite super::Human;
        /// The field `characters` of [`Film`](super::Film).
        pub Characters: super::Film, "characters" => ::std::option::Option<::std::vec::Vec<super::Character>>, composite super::Character;
        /// The field `type` of [`Film`](super::Film).
        pub Type: super::Film, "type" => ::std::option::Option<::std::string::String>;
        /// The field `summary` of [`Film`](super::Film).
        pub Summary: super::Film, "summary" => ::std::option::Option<::std::string::String>;
        /// The field `rating` of [`Film`](super::Film).
        pub Rating: super::Film, "rating" => ::std::option::Option<f64>;
        /// The field `notes` of [`Film`](super::Film).
        pub Notes: super::Film, "notes" => ::std::option::Option<::cortenql_module::api::scalars::BackingData<crate::tests::Notes>>;
        /// The field `sources` of [`Film`](super::Film).
        pub Sources: super::Film, "sources" => ::cortenql_module::api::scalars::BackingData<crate::tests::Notes>;
        /// The name of the object type, for selections.
        pub Typename: super::Film, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for film::Id {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::Title {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::Episode {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::DirectorId {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::Director {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Film.characters`.")]
    pub struct FilmCharactersArguments = "Film_Characters_Arguments", FilmCharactersArgumentsBuilder, arguments of "Film", "characters";
}
impl FilmCharactersArguments {
    /// The value of `limit`.
    pub fn limit(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("limit")
    }
}
impl FilmCharactersArgumentsBuilder {
    /// Sets the field `limit`.
    pub fn limit(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("limit", value.into_field());
        self
    }
}
/// Markers for the fields of [`FilmCharactersArguments`], which name a field in resolvers and selections.
pub mod film_characters_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `limit` of [`FilmCharactersArguments`](super::FilmCharactersArguments).
        pub Limit: super::FilmCharactersArguments, "limit";
    }
}
impl ::cortenql_module::api::access_check::OwnField for film::Characters {
    type Arguments = FilmCharactersArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for film::Characters {
    type Query = Query;
    type Arguments = FilmCharactersArguments;
    const IS_SELECTIVE: bool = true;
}
impl ::cortenql_module::api::resolver::UnbatchedField for film::Characters {}
impl ::cortenql_module::api::resolver::HasObjectValue for film::Characters {}
impl ::cortenql_module::api::resolver::SelectiveField for film::Characters {}
impl ::cortenql_module::api::access_check::OwnField for film::Type {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::Summary {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for film::Summary {
    type Query = Query;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for film::Summary {}
impl ::cortenql_module::api::resolver::HasObjectValue for film::Summary {}
impl ::cortenql_module::api::access_check::OwnField for film::Rating {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for film::Rating {
    type Query = Query;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::BatchedField for film::Rating {}
impl ::cortenql_module::api::resolver::HasObjectValue for film::Rating {}
impl ::cortenql_module::api::access_check::OwnField for film::Notes {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film::Sources {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_abstract! {
    /// The interface `Character` of the schema.
    pub enum Character = "Character" { Human, Droid }
}
impl ::cortenql_module::api::reflect::NodeOutput for Character {}
impl Character {
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Character>>> {
        self.base().read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Character>> {
        self.base().try_read("id", ::std::option::Option::None)
    }
    /// The field `name`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.base().read("name", ::std::option::Option::None)
    }
    /// Like [`name`](Self::name), but gives the failure if there was one.
    pub fn try_name(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.base().try_read("name", ::std::option::Option::None)
    }
}
/// Markers for the fields of [`Character`], which name a field in resolvers and selections.
pub mod character {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`Character`](super::Character).
        pub Id: super::Character, "id" => ::cortenql_module::api::global_id::GlobalId<super::Character>;
        /// The field `name` of [`Character`](super::Character).
        pub Name: super::Character, "name" => ::std::option::Option<::std::string::String>;
        /// The name of the object type, for selections.
        pub Typename: super::Character, "__typename";
    }
}

::cortenql_module::api::graphql_object! {
    /// The type `Human` of the schema.
    pub struct Human = "Human", HumanBuilder;
}
impl Human {
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Human>>> {
        self.0.read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Human>> {
        self.0.try_read("id", ::std::option::Option::None)
    }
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
    /// The field `friends`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn friends(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Character>>> {
        self.0.read("friends", ::std::option::Option::None)
    }
    /// Like [`friends`](Self::friends), but gives the failure if there was one.
    pub fn try_friends(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<Character>>> {
        self.0.try_read("friends", ::std::option::Option::None)
    }
    /// The field `homeworld`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn homeworld(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("homeworld", ::std::option::Option::None)
    }
    /// Like [`homeworld`](Self::homeworld), but gives the failure if there was one.
    pub fn try_homeworld(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("homeworld", ::std::option::Option::None)
    }
    /// The field `scores`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn scores(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<::std::vec::Vec<i32>>>>> {
        self.0.read("scores", ::std::option::Option::None)
    }
    /// Like [`scores`](Self::scores), but gives the failure if there was one.
    pub fn try_scores(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<::std::vec::Vec<i32>>>>> {
        self.0.try_read("scores", ::std::option::Option::None)
    }
}
impl HumanBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::global_id::GlobalId<Human>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `name`.
    pub fn name(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    /// Sets the field `friends`.
    pub fn friends(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<Character>>>) -> Self {
        self.0.put("friends", value.into_field());
        self
    }
    /// Sets the field `homeworld`.
    pub fn homeworld(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("homeworld", value.into_field());
        self
    }
    /// Sets the field `scores`.
    pub fn scores(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<::std::option::Option<::std::vec::Vec<i32>>>>>) -> Self {
        self.0.put("scores", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::NodeOutput for Human {}
impl ::cortenql_module::api::reflect::NodeObject for Human {}
impl ::cortenql_module::api::resolver::ResolverNode for Human {
    const IS_SELECTIVE: bool = true;
}
impl ::cortenql_module::api::resolver::BatchedNode for Human {}
impl ::cortenql_module::api::resolver::SelectiveNode for Human {}
impl ::cortenql_module::api::access_check::OwnType for Human {}
/// Markers for the fields of [`Human`], which name a field in resolvers and selections.
pub mod human {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`Human`](super::Human).
        pub Id: super::Human, "id" => ::cortenql_module::api::global_id::GlobalId<super::Human>;
        /// The field `name` of [`Human`](super::Human).
        pub Name: super::Human, "name" => ::std::option::Option<::std::string::String>;
        /// The field `friends` of [`Human`](super::Human).
        pub Friends: super::Human, "friends" => ::std::option::Option<::std::vec::Vec<super::Character>>, composite super::Character;
        /// The field `homeworld` of [`Human`](super::Human).
        pub Homeworld: super::Human, "homeworld" => ::std::option::Option<::std::string::String>;
        /// The field `scores` of [`Human`](super::Human).
        pub Scores: super::Human, "scores" => ::std::option::Option<::std::vec::Vec<::std::option::Option<::std::vec::Vec<i32>>>>;
        /// The name of the object type, for selections.
        pub Typename: super::Human, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for human::Id {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for human::Name {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for human::Friends {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for human::Homeworld {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for human::Scores {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_object! {
    /// The type `Droid` of the schema.
    pub struct Droid = "Droid", DroidBuilder;
}
impl Droid {
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Droid>>> {
        self.0.read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Droid>> {
        self.0.try_read("id", ::std::option::Option::None)
    }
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
    /// The field `function`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn function(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("function", ::std::option::Option::None)
    }
    /// Like [`function`](Self::function), but gives the failure if there was one.
    pub fn try_function(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.try_read("function", ::std::option::Option::None)
    }
}
impl DroidBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::global_id::GlobalId<Droid>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `name`.
    pub fn name(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("name", value.into_field());
        self
    }
    /// Sets the field `function`.
    pub fn function(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("function", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::NodeOutput for Droid {}
impl ::cortenql_module::api::reflect::NodeObject for Droid {}
impl ::cortenql_module::api::resolver::ResolverNode for Droid {
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedNode for Droid {}
impl ::cortenql_module::api::access_check::OwnType for Droid {}
/// Markers for the fields of [`Droid`], which name a field in resolvers and selections.
pub mod droid {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`Droid`](super::Droid).
        pub Id: super::Droid, "id" => ::cortenql_module::api::global_id::GlobalId<super::Droid>;
        /// The field `name` of [`Droid`](super::Droid).
        pub Name: super::Droid, "name" => ::std::option::Option<::std::string::String>;
        /// The field `function` of [`Droid`](super::Droid).
        pub Function: super::Droid, "function" => ::std::string::String;
        /// The name of the object type, for selections.
        pub Typename: super::Droid, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for droid::Id {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for droid::Name {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for droid::Function {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_abstract! {
    /// The union `SearchResult` of the schema.
    pub enum SearchResult = "SearchResult" { Film, Human, Droid }
}
/// Markers for the fields of [`SearchResult`], which name a field in resolvers and selections.
pub mod search_result {
    ::cortenql_module::api::graphql_fields! {
        /// The name of the object type, for selections.
        pub Typename: super::SearchResult, "__typename";
    }
}

::cortenql_module::api::graphql_enum! {
    /// The enum `Episode` of the schema.
    pub enum Episode = "Episode" {
        #[cfg_attr(not(doctest), doc = "Episode four.")]
        NewHope = "NEW_HOPE",
        /// `EMPIRE` in the schema.
        Empire = "EMPIRE",
        /// `JEDI` in the schema.
        Jedi = "JEDI",
    }
}

::cortenql_module::api::graphql_input! {
    /// The input type `SearchFilter` of the schema.
    pub struct SearchFilter = "SearchFilter", SearchFilterBuilder;
}
impl SearchFilter {
    /// The value of `text`.
    pub fn text(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("text")
    }
    /// The value of `episode`.
    pub fn episode(&self) -> ::cortenql_module::api::Result<::std::option::Option<Episode>> {
        self.0.read("episode")
    }
    /// The value of `ids`.
    pub fn ids(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::cortenql_module::api::global_id::GlobalId<Character>>>> {
        self.0.read("ids")
    }
    /// The value of `nested`.
    pub fn nested(&self) -> ::cortenql_module::api::Result<::std::option::Option<SearchFilter>> {
        self.0.read("nested")
    }
}
impl SearchFilterBuilder {
    /// Sets the field `text`.
    pub fn text(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("text", value.into_field());
        self
    }
    /// Sets the field `episode`.
    pub fn episode(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Episode>>) -> Self {
        self.0.put("episode", value.into_field());
        self
    }
    /// Sets the field `ids`.
    pub fn ids(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<::cortenql_module::api::global_id::GlobalId<Character>>>>) -> Self {
        self.0.put("ids", value.into_field());
        self
    }
    /// Sets the field `nested`.
    pub fn nested(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<SearchFilter>>) -> Self {
        self.0.put("nested", value.into_field());
        self
    }
}
/// Markers for the fields of [`SearchFilter`], which name a field in resolvers and selections.
pub mod search_filter {
    ::cortenql_module::api::graphql_fields! {
        /// The field `text` of [`SearchFilter`](super::SearchFilter).
        pub Text: super::SearchFilter, "text";
        /// The field `episode` of [`SearchFilter`](super::SearchFilter).
        pub Episode: super::SearchFilter, "episode";
        /// The field `ids` of [`SearchFilter`](super::SearchFilter).
        pub Ids: super::SearchFilter, "ids";
        /// The field `nested` of [`SearchFilter`](super::SearchFilter).
        pub Nested: super::SearchFilter, "nested";
    }
}

::cortenql_module::api::graphql_input! {
    /// The input type `RenameFilmInput` of the schema.
    pub struct RenameFilmInput = "RenameFilmInput", RenameFilmInputBuilder;
}
impl RenameFilmInput {
    /// The value of `byId`.
    pub fn by_id(&self) -> ::cortenql_module::api::Result<::std::option::Option<RenameById>> {
        self.0.read("byId")
    }
    /// The value of `title`.
    pub fn title(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("title")
    }
}
impl RenameFilmInputBuilder {
    /// Sets the field `byId`.
    pub fn by_id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<RenameById>>) -> Self {
        self.0.put("byId", value.into_field());
        self
    }
    /// Sets the field `title`.
    pub fn title(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
}
/// Markers for the fields of [`RenameFilmInput`], which name a field in resolvers and selections.
pub mod rename_film_input {
    ::cortenql_module::api::graphql_fields! {
        /// The field `byId` of [`RenameFilmInput`](super::RenameFilmInput).
        pub ById: super::RenameFilmInput, "byId";
        /// The field `title` of [`RenameFilmInput`](super::RenameFilmInput).
        pub Title: super::RenameFilmInput, "title";
    }
}

::cortenql_module::api::graphql_input! {
    /// The input type `RenameById` of the schema.
    pub struct RenameById = "RenameById", RenameByIdBuilder;
}
impl RenameById {
    /// The value of `id`.
    pub fn id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Film>> {
        self.0.read("id")
    }
    /// The value of `title`.
    pub fn title(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.read("title")
    }
}
impl RenameByIdBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::global_id::GlobalId<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `title`.
    pub fn title(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("title", value.into_field());
        self
    }
}
/// Markers for the fields of [`RenameById`], which name a field in resolvers and selections.
pub mod rename_by_id {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`RenameById`](super::RenameById).
        pub Id: super::RenameById, "id";
        /// The field `title` of [`RenameById`](super::RenameById).
        pub Title: super::RenameById, "title";
    }
}

::cortenql_module::api::graphql_object! {
    /// The type `FilmConnection` of the schema.
    pub struct FilmConnection = "FilmConnection", FilmConnectionBuilder;
}
impl FilmConnection {
    /// The field `edges`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn edges(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<FilmEdge>>>> {
        self.0.read("edges", ::std::option::Option::None)
    }
    /// Like [`edges`](Self::edges), but gives the failure if there was one.
    pub fn try_edges(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<FilmEdge>>>> {
        self.0.try_read("edges", ::std::option::Option::None)
    }
    /// The field `pageInfo`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn page_info(&self) -> ::cortenql_module::api::Result<::std::option::Option<PageInfo>> {
        self.0.read("pageInfo", ::std::option::Option::None)
    }
    /// Like [`page_info`](Self::page_info), but gives the failure if there was one.
    pub fn try_page_info(&self) -> ::cortenql_module::api::Result<PageInfo> {
        self.0.try_read("pageInfo", ::std::option::Option::None)
    }
}
impl FilmConnectionBuilder {
    /// Sets the field `edges`.
    pub fn edges(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::vec::Vec<::std::option::Option<FilmEdge>>>>) -> Self {
        self.0.put("edges", value.into_field());
        self
    }
    /// Sets the field `pageInfo`.
    pub fn page_info(mut self, value: impl ::cortenql_module::api::output_value::IntoField<PageInfo>) -> Self {
        self.0.put("pageInfo", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for FilmConnection {}
impl ::cortenql_module::api::reflect::Connection for FilmConnection {
    type Edge = FilmEdge;
}
impl ::cortenql_module::api::connection::ConnectionBuilder for FilmConnectionBuilder {
    type Connection = FilmConnection;
    fn object_builder(&mut self) -> &mut ::cortenql_module::api::object_builder::ObjectBuilder<FilmConnection> {
        &mut self.0
    }
}
/// Markers for the fields of [`FilmConnection`], which name a field in resolvers and selections.
pub mod film_connection {
    ::cortenql_module::api::graphql_fields! {
        /// The field `edges` of [`FilmConnection`](super::FilmConnection).
        pub Edges: super::FilmConnection, "edges" => ::std::option::Option<::std::vec::Vec<::std::option::Option<super::FilmEdge>>>, composite super::FilmEdge;
        /// The field `pageInfo` of [`FilmConnection`](super::FilmConnection).
        pub PageInfo: super::FilmConnection, "pageInfo" => super::PageInfo, composite super::PageInfo;
        /// The name of the object type, for selections.
        pub Typename: super::FilmConnection, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for film_connection::Edges {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film_connection::PageInfo {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_object! {
    /// The type `FilmEdge` of the schema.
    pub struct FilmEdge = "FilmEdge", FilmEdgeBuilder;
}
impl FilmEdge {
    /// The field `node`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn node(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.read("node", ::std::option::Option::None)
    }
    /// Like [`node`](Self::node), but gives the failure if there was one.
    pub fn try_node(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.try_read("node", ::std::option::Option::None)
    }
    /// The field `cursor`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn cursor(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("cursor", ::std::option::Option::None)
    }
    /// Like [`cursor`](Self::cursor), but gives the failure if there was one.
    pub fn try_cursor(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.try_read("cursor", ::std::option::Option::None)
    }
}
impl FilmEdgeBuilder {
    /// Sets the field `node`.
    pub fn node(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Film>>) -> Self {
        self.0.put("node", value.into_field());
        self
    }
    /// Sets the field `cursor`.
    pub fn cursor(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("cursor", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for FilmEdge {}
impl ::cortenql_module::api::reflect::Edge for FilmEdge {
    type Node = Film;
}
/// Markers for the fields of [`FilmEdge`], which name a field in resolvers and selections.
pub mod film_edge {
    ::cortenql_module::api::graphql_fields! {
        /// The field `node` of [`FilmEdge`](super::FilmEdge).
        pub Node: super::FilmEdge, "node" => ::std::option::Option<super::Film>, composite super::Film;
        /// The field `cursor` of [`FilmEdge`](super::FilmEdge).
        pub Cursor: super::FilmEdge, "cursor" => ::std::string::String;
        /// The name of the object type, for selections.
        pub Typename: super::FilmEdge, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for film_edge::Node {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for film_edge::Cursor {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_object! {
    /// The type `Scalars` of the schema.
    pub struct Scalars = "Scalars", ScalarsBuilder;
}
impl Scalars {
    /// The field `int`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn int(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("int", ::std::option::Option::None)
    }
    /// Like [`int`](Self::int), but gives the failure if there was one.
    pub fn try_int(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.try_read("int", ::std::option::Option::None)
    }
    /// The field `short`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn short(&self) -> ::cortenql_module::api::Result<::std::option::Option<i16>> {
        self.0.read("short", ::std::option::Option::None)
    }
    /// Like [`short`](Self::short), but gives the failure if there was one.
    pub fn try_short(&self) -> ::cortenql_module::api::Result<::std::option::Option<i16>> {
        self.0.try_read("short", ::std::option::Option::None)
    }
    /// The field `byte`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn byte(&self) -> ::cortenql_module::api::Result<::std::option::Option<i8>> {
        self.0.read("byte", ::std::option::Option::None)
    }
    /// Like [`byte`](Self::byte), but gives the failure if there was one.
    pub fn try_byte(&self) -> ::cortenql_module::api::Result<::std::option::Option<i8>> {
        self.0.try_read("byte", ::std::option::Option::None)
    }
    /// The field `long`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn long(&self) -> ::cortenql_module::api::Result<::std::option::Option<i64>> {
        self.0.read("long", ::std::option::Option::None)
    }
    /// Like [`long`](Self::long), but gives the failure if there was one.
    pub fn try_long(&self) -> ::cortenql_module::api::Result<::std::option::Option<i64>> {
        self.0.try_read("long", ::std::option::Option::None)
    }
    /// The field `float`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn float(&self) -> ::cortenql_module::api::Result<::std::option::Option<f64>> {
        self.0.read("float", ::std::option::Option::None)
    }
    /// Like [`float`](Self::float), but gives the failure if there was one.
    pub fn try_float(&self) -> ::cortenql_module::api::Result<::std::option::Option<f64>> {
        self.0.try_read("float", ::std::option::Option::None)
    }
    /// The field `boolean`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn boolean(&self) -> ::cortenql_module::api::Result<::std::option::Option<bool>> {
        self.0.read("boolean", ::std::option::Option::None)
    }
    /// Like [`boolean`](Self::boolean), but gives the failure if there was one.
    pub fn try_boolean(&self) -> ::cortenql_module::api::Result<::std::option::Option<bool>> {
        self.0.try_read("boolean", ::std::option::Option::None)
    }
    /// The field `string`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn string(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("string", ::std::option::Option::None)
    }
    /// Like [`string`](Self::string), but gives the failure if there was one.
    pub fn try_string(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("string", ::std::option::Option::None)
    }
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.try_read("id", ::std::option::Option::None)
    }
    /// The field `date`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn date(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::NaiveDate>> {
        self.0.read("date", ::std::option::Option::None)
    }
    /// Like [`date`](Self::date), but gives the failure if there was one.
    pub fn try_date(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::NaiveDate>> {
        self.0.try_read("date", ::std::option::Option::None)
    }
    /// The field `dateTime`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn date_time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>> {
        self.0.read("dateTime", ::std::option::Option::None)
    }
    /// Like [`date_time`](Self::date_time), but gives the failure if there was one.
    pub fn try_date_time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>> {
        self.0.try_read("dateTime", ::std::option::Option::None)
    }
    /// The field `time`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::OffsetTime>> {
        self.0.read("time", ::std::option::Option::None)
    }
    /// Like [`time`](Self::time), but gives the failure if there was one.
    pub fn try_time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::OffsetTime>> {
        self.0.try_read("time", ::std::option::Option::None)
    }
    /// The field `bigInteger`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn big_integer(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigInteger>> {
        self.0.read("bigInteger", ::std::option::Option::None)
    }
    /// Like [`big_integer`](Self::big_integer), but gives the failure if there was one.
    pub fn try_big_integer(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigInteger>> {
        self.0.try_read("bigInteger", ::std::option::Option::None)
    }
    /// The field `bigDecimal`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn big_decimal(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigDecimal>> {
        self.0.read("bigDecimal", ::std::option::Option::None)
    }
    /// Like [`big_decimal`](Self::big_decimal), but gives the failure if there was one.
    pub fn try_big_decimal(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigDecimal>> {
        self.0.try_read("bigDecimal", ::std::option::Option::None)
    }
    /// The field `json`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn json(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::JsonValue>> {
        self.0.read("json", ::std::option::Option::None)
    }
    /// Like [`json`](Self::json), but gives the failure if there was one.
    pub fn try_json(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::JsonValue>> {
        self.0.try_read("json", ::std::option::Option::None)
    }
}
impl ScalarsBuilder {
    /// Sets the field `int`.
    pub fn int(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("int", value.into_field());
        self
    }
    /// Sets the field `short`.
    pub fn short(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i16>>) -> Self {
        self.0.put("short", value.into_field());
        self
    }
    /// Sets the field `byte`.
    pub fn byte(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i8>>) -> Self {
        self.0.put("byte", value.into_field());
        self
    }
    /// Sets the field `long`.
    pub fn long(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i64>>) -> Self {
        self.0.put("long", value.into_field());
        self
    }
    /// Sets the field `float`.
    pub fn float(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<f64>>) -> Self {
        self.0.put("float", value.into_field());
        self
    }
    /// Sets the field `boolean`.
    pub fn boolean(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<bool>>) -> Self {
        self.0.put("boolean", value.into_field());
        self
    }
    /// Sets the field `string`.
    pub fn string(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("string", value.into_field());
        self
    }
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `date`.
    pub fn date(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::NaiveDate>>) -> Self {
        self.0.put("date", value.into_field());
        self
    }
    /// Sets the field `dateTime`.
    pub fn date_time(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>>) -> Self {
        self.0.put("dateTime", value.into_field());
        self
    }
    /// Sets the field `time`.
    pub fn time(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::OffsetTime>>) -> Self {
        self.0.put("time", value.into_field());
        self
    }
    /// Sets the field `bigInteger`.
    pub fn big_integer(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::BigInteger>>) -> Self {
        self.0.put("bigInteger", value.into_field());
        self
    }
    /// Sets the field `bigDecimal`.
    pub fn big_decimal(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::BigDecimal>>) -> Self {
        self.0.put("bigDecimal", value.into_field());
        self
    }
    /// Sets the field `json`.
    pub fn json(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::JsonValue>>) -> Self {
        self.0.put("json", value.into_field());
        self
    }
}
impl ::cortenql_module::api::access_check::OwnType for Scalars {}
/// Markers for the fields of [`Scalars`], which name a field in resolvers and selections.
pub mod scalars {
    ::cortenql_module::api::graphql_fields! {
        /// The field `int` of [`Scalars`](super::Scalars).
        pub Int: super::Scalars, "int" => ::std::option::Option<i32>;
        /// The field `short` of [`Scalars`](super::Scalars).
        pub Short: super::Scalars, "short" => ::std::option::Option<i16>;
        /// The field `byte` of [`Scalars`](super::Scalars).
        pub Byte: super::Scalars, "byte" => ::std::option::Option<i8>;
        /// The field `long` of [`Scalars`](super::Scalars).
        pub Long: super::Scalars, "long" => ::std::option::Option<i64>;
        /// The field `float` of [`Scalars`](super::Scalars).
        pub Float: super::Scalars, "float" => ::std::option::Option<f64>;
        /// The field `boolean` of [`Scalars`](super::Scalars).
        pub Boolean: super::Scalars, "boolean" => ::std::option::Option<bool>;
        /// The field `string` of [`Scalars`](super::Scalars).
        pub String: super::Scalars, "string" => ::std::option::Option<::std::string::String>;
        /// The field `id` of [`Scalars`](super::Scalars).
        pub Id: super::Scalars, "id" => ::std::option::Option<::std::string::String>;
        /// The field `date` of [`Scalars`](super::Scalars).
        pub Date: super::Scalars, "date" => ::std::option::Option<::cortenql_module::api::scalars::NaiveDate>;
        /// The field `dateTime` of [`Scalars`](super::Scalars).
        pub DateTime: super::Scalars, "dateTime" => ::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>;
        /// The field `time` of [`Scalars`](super::Scalars).
        pub Time: super::Scalars, "time" => ::std::option::Option<::cortenql_module::api::scalars::OffsetTime>;
        /// The field `bigInteger` of [`Scalars`](super::Scalars).
        pub BigInteger: super::Scalars, "bigInteger" => ::std::option::Option<::cortenql_module::api::scalars::BigInteger>;
        /// The field `bigDecimal` of [`Scalars`](super::Scalars).
        pub BigDecimal: super::Scalars, "bigDecimal" => ::std::option::Option<::cortenql_module::api::scalars::BigDecimal>;
        /// The field `json` of [`Scalars`](super::Scalars).
        pub Json: super::Scalars, "json" => ::std::option::Option<::cortenql_module::api::scalars::JsonValue>;
        /// The name of the object type, for selections.
        pub Typename: super::Scalars, "__typename";
    }
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Int {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Short {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Byte {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Long {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Float {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Boolean {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::String {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Id {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Date {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::DateTime {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Time {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::BigInteger {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::BigDecimal {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::access_check::OwnField for scalars::Json {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_input! {
    /// The input type `ScalarsInput` of the schema.
    pub struct ScalarsInput = "ScalarsInput", ScalarsInputBuilder;
}
impl ScalarsInput {
    /// The value of `int`.
    pub fn int(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("int")
    }
    /// The value of `short`.
    pub fn short(&self) -> ::cortenql_module::api::Result<::std::option::Option<i16>> {
        self.0.read("short")
    }
    /// The value of `byte`.
    pub fn byte(&self) -> ::cortenql_module::api::Result<::std::option::Option<i8>> {
        self.0.read("byte")
    }
    /// The value of `long`.
    pub fn long(&self) -> ::cortenql_module::api::Result<::std::option::Option<i64>> {
        self.0.read("long")
    }
    /// The value of `float`.
    pub fn float(&self) -> ::cortenql_module::api::Result<::std::option::Option<f64>> {
        self.0.read("float")
    }
    /// The value of `boolean`.
    pub fn boolean(&self) -> ::cortenql_module::api::Result<::std::option::Option<bool>> {
        self.0.read("boolean")
    }
    /// The value of `string`.
    pub fn string(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("string")
    }
    /// The value of `id`.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("id")
    }
    /// The value of `date`.
    pub fn date(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::NaiveDate>> {
        self.0.read("date")
    }
    /// The value of `dateTime`.
    pub fn date_time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>> {
        self.0.read("dateTime")
    }
    /// The value of `time`.
    pub fn time(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::OffsetTime>> {
        self.0.read("time")
    }
    /// The value of `bigInteger`.
    pub fn big_integer(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigInteger>> {
        self.0.read("bigInteger")
    }
    /// The value of `bigDecimal`.
    pub fn big_decimal(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::BigDecimal>> {
        self.0.read("bigDecimal")
    }
    /// The value of `json`.
    pub fn json(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::scalars::JsonValue>> {
        self.0.read("json")
    }
}
impl ScalarsInputBuilder {
    /// Sets the field `int`.
    pub fn int(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("int", value.into_field());
        self
    }
    /// Sets the field `short`.
    pub fn short(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i16>>) -> Self {
        self.0.put("short", value.into_field());
        self
    }
    /// Sets the field `byte`.
    pub fn byte(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i8>>) -> Self {
        self.0.put("byte", value.into_field());
        self
    }
    /// Sets the field `long`.
    pub fn long(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i64>>) -> Self {
        self.0.put("long", value.into_field());
        self
    }
    /// Sets the field `float`.
    pub fn float(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<f64>>) -> Self {
        self.0.put("float", value.into_field());
        self
    }
    /// Sets the field `boolean`.
    pub fn boolean(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<bool>>) -> Self {
        self.0.put("boolean", value.into_field());
        self
    }
    /// Sets the field `string`.
    pub fn string(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("string", value.into_field());
        self
    }
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
    /// Sets the field `date`.
    pub fn date(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::NaiveDate>>) -> Self {
        self.0.put("date", value.into_field());
        self
    }
    /// Sets the field `dateTime`.
    pub fn date_time(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::UtcDateTime>>) -> Self {
        self.0.put("dateTime", value.into_field());
        self
    }
    /// Sets the field `time`.
    pub fn time(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::OffsetTime>>) -> Self {
        self.0.put("time", value.into_field());
        self
    }
    /// Sets the field `bigInteger`.
    pub fn big_integer(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::BigInteger>>) -> Self {
        self.0.put("bigInteger", value.into_field());
        self
    }
    /// Sets the field `bigDecimal`.
    pub fn big_decimal(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::BigDecimal>>) -> Self {
        self.0.put("bigDecimal", value.into_field());
        self
    }
    /// Sets the field `json`.
    pub fn json(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::cortenql_module::api::scalars::JsonValue>>) -> Self {
        self.0.put("json", value.into_field());
        self
    }
}
/// Markers for the fields of [`ScalarsInput`], which name a field in resolvers and selections.
pub mod scalars_input {
    ::cortenql_module::api::graphql_fields! {
        /// The field `int` of [`ScalarsInput`](super::ScalarsInput).
        pub Int: super::ScalarsInput, "int";
        /// The field `short` of [`ScalarsInput`](super::ScalarsInput).
        pub Short: super::ScalarsInput, "short";
        /// The field `byte` of [`ScalarsInput`](super::ScalarsInput).
        pub Byte: super::ScalarsInput, "byte";
        /// The field `long` of [`ScalarsInput`](super::ScalarsInput).
        pub Long: super::ScalarsInput, "long";
        /// The field `float` of [`ScalarsInput`](super::ScalarsInput).
        pub Float: super::ScalarsInput, "float";
        /// The field `boolean` of [`ScalarsInput`](super::ScalarsInput).
        pub Boolean: super::ScalarsInput, "boolean";
        /// The field `string` of [`ScalarsInput`](super::ScalarsInput).
        pub String: super::ScalarsInput, "string";
        /// The field `id` of [`ScalarsInput`](super::ScalarsInput).
        pub Id: super::ScalarsInput, "id";
        /// The field `date` of [`ScalarsInput`](super::ScalarsInput).
        pub Date: super::ScalarsInput, "date";
        /// The field `dateTime` of [`ScalarsInput`](super::ScalarsInput).
        pub DateTime: super::ScalarsInput, "dateTime";
        /// The field `time` of [`ScalarsInput`](super::ScalarsInput).
        pub Time: super::ScalarsInput, "time";
        /// The field `bigInteger` of [`ScalarsInput`](super::ScalarsInput).
        pub BigInteger: super::ScalarsInput, "bigInteger";
        /// The field `bigDecimal` of [`ScalarsInput`](super::ScalarsInput).
        pub BigDecimal: super::ScalarsInput, "bigDecimal";
        /// The field `json` of [`ScalarsInput`](super::ScalarsInput).
        pub Json: super::ScalarsInput, "json";
    }
}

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

::cortenql_module::api::graphql_abstract! {
    /// The interface `Node` of the schema.
    pub enum Node = "Node" { Film, Human, Droid }
}
impl ::cortenql_module::api::reflect::NodeOutput for Node {}
impl Node {
    /// The field `id`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::option::Option<::cortenql_module::api::global_id::GlobalId<Node>>> {
        self.base().read("id", ::std::option::Option::None)
    }
    /// Like [`id`](Self::id), but gives the failure if there was one.
    pub fn try_id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Node>> {
        self.base().try_read("id", ::std::option::Option::None)
    }
}
/// Markers for the fields of [`Node`], which name a field in resolvers and selections.
pub mod node {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`Node`](super::Node).
        pub Id: super::Node, "id" => ::cortenql_module::api::global_id::GlobalId<super::Node>;
        /// The name of the object type, for selections.
        pub Typename: super::Node, "__typename";
    }
}

::cortenql_module::api::graphql_object! {
    /// The type `Query` of the schema.
    pub struct Query = "Query", QueryBuilder;
}
impl Query {
    /// The field `film`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.read("film", ::std::option::Option::None)
    }
    /// Like [`film`](Self::film), but gives the failure if there was one.
    pub fn try_film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.try_read("film", ::std::option::Option::None)
    }
    /// The field `films`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn films(&self) -> ::cortenql_module::api::Result<::std::option::Option<FilmConnection>> {
        self.0.read("films", ::std::option::Option::None)
    }
    /// Like [`films`](Self::films), but gives the failure if there was one.
    pub fn try_films(&self) -> ::cortenql_module::api::Result<::std::option::Option<FilmConnection>> {
        self.0.try_read("films", ::std::option::Option::None)
    }
    /// The field `search`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn search(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<SearchResult>>> {
        self.0.read("search", ::std::option::Option::None)
    }
    /// Like [`search`](Self::search), but gives the failure if there was one.
    pub fn try_search(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<SearchResult>> {
        self.0.try_read("search", ::std::option::Option::None)
    }
    /// The field `heroes`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn heroes(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<Character>>>> {
        self.0.read("heroes", ::std::option::Option::None)
    }
    /// Like [`heroes`](Self::heroes), but gives the failure if there was one.
    pub fn try_heroes(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<::std::option::Option<Character>>> {
        self.0.try_read("heroes", ::std::option::Option::None)
    }
    /// The field `statistics`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn statistics(&self) -> ::cortenql_module::api::Result<::std::option::Option<Statistics>> {
        self.0.read("statistics", ::std::option::Option::None)
    }
    /// Like [`statistics`](Self::statistics), but gives the failure if there was one.
    pub fn try_statistics(&self) -> ::cortenql_module::api::Result<::std::option::Option<Statistics>> {
        self.0.try_read("statistics", ::std::option::Option::None)
    }
    /// The field `echo`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn echo(&self) -> ::cortenql_module::api::Result<::std::option::Option<Scalars>> {
        self.0.read("echo", ::std::option::Option::None)
    }
    /// Like [`echo`](Self::echo), but gives the failure if there was one.
    pub fn try_echo(&self) -> ::cortenql_module::api::Result<::std::option::Option<Scalars>> {
        self.0.try_read("echo", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "Fetches an object given its ID")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn node(&self) -> ::cortenql_module::api::Result<::std::option::Option<Node>> {
        self.0.read("node", ::std::option::Option::None)
    }
    /// Like [`node`](Self::node), but gives the failure if there was one.
    pub fn try_node(&self) -> ::cortenql_module::api::Result<::std::option::Option<Node>> {
        self.0.try_read("node", ::std::option::Option::None)
    }
    #[cfg_attr(not(doctest), doc = "Fetches objects given their IDs")]
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn nodes(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::vec::Vec<::std::option::Option<Node>>>> {
        self.0.read("nodes", ::std::option::Option::None)
    }
    /// Like [`nodes`](Self::nodes), but gives the failure if there was one.
    pub fn try_nodes(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<::std::option::Option<Node>>> {
        self.0.try_read("nodes", ::std::option::Option::None)
    }
}
impl QueryBuilder {
    /// Sets the field `film`.
    pub fn film(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Film>>) -> Self {
        self.0.put("film", value.into_field());
        self
    }
    /// Sets the field `films`.
    pub fn films(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<FilmConnection>>) -> Self {
        self.0.put("films", value.into_field());
        self
    }
    /// Sets the field `search`.
    pub fn search(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<SearchResult>>) -> Self {
        self.0.put("search", value.into_field());
        self
    }
    /// Sets the field `heroes`.
    pub fn heroes(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<::std::option::Option<Character>>>) -> Self {
        self.0.put("heroes", value.into_field());
        self
    }
    /// Sets the field `statistics`.
    pub fn statistics(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Statistics>>) -> Self {
        self.0.put("statistics", value.into_field());
        self
    }
    /// Sets the field `echo`.
    pub fn echo(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Scalars>>) -> Self {
        self.0.put("echo", value.into_field());
        self
    }
    /// Sets the field `node`.
    pub fn node(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Node>>) -> Self {
        self.0.put("node", value.into_field());
        self
    }
    /// Sets the field `nodes`.
    pub fn nodes(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<::std::option::Option<Node>>>) -> Self {
        self.0.put("nodes", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::Query for Query {}
/// Markers for the fields of [`Query`], which name a field in resolvers and selections.
pub mod query {
    ::cortenql_module::api::graphql_fields! {
        /// The field `film` of [`Query`](super::Query).
        pub Film: super::Query, "film" => ::std::option::Option<super::Film>, composite super::Film;
        /// The field `films` of [`Query`](super::Query).
        pub Films: super::Query, "films" => ::std::option::Option<super::FilmConnection>, composite super::FilmConnection;
        /// The field `search` of [`Query`](super::Query).
        pub Search: super::Query, "search" => ::std::vec::Vec<super::SearchResult>, composite super::SearchResult;
        /// The field `heroes` of [`Query`](super::Query).
        pub Heroes: super::Query, "heroes" => ::std::vec::Vec<::std::option::Option<super::Character>>, composite super::Character;
        /// The field `statistics` of [`Query`](super::Query).
        pub Statistics: super::Query, "statistics" => ::std::option::Option<super::Statistics>, composite super::Statistics;
        /// The field `echo` of [`Query`](super::Query).
        pub Echo: super::Query, "echo" => ::std::option::Option<super::Scalars>, composite super::Scalars;
        /// The field `node` of [`Query`](super::Query).
        pub Node: super::Query, "node" => ::std::option::Option<super::Node>, composite super::Node;
        /// The field `nodes` of [`Query`](super::Query).
        pub Nodes: super::Query, "nodes" => ::std::vec::Vec<::std::option::Option<super::Node>>, composite super::Node;
        /// The name of the object type, for selections.
        pub Typename: super::Query, "__typename";
    }
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.film`.")]
    pub struct QueryFilmArguments = "Query_Film_Arguments", QueryFilmArgumentsBuilder, arguments of "Query", "film";
}
impl QueryFilmArguments {
    /// The value of `id`.
    pub fn id(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::global_id::GlobalId<Film>> {
        self.0.read("id")
    }
}
impl QueryFilmArgumentsBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::cortenql_module::api::global_id::GlobalId<Film>>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
}
/// Markers for the fields of [`QueryFilmArguments`], which name a field in resolvers and selections.
pub mod query_film_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`QueryFilmArguments`](super::QueryFilmArguments).
        pub Id: super::QueryFilmArguments, "id";
    }
}
impl ::cortenql_module::api::reflect::RootObjectField for query::Film {
    type Arguments = QueryFilmArguments;
    const PATH: &'static [&'static str] = &["film"];
}
impl ::cortenql_module::api::access_check::OwnField for query::Film {
    type Arguments = QueryFilmArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Film {
    type Query = Query;
    type Arguments = QueryFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Film {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Film {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.films`.")]
    pub struct QueryFilmsArguments = "Query_Films_Arguments", QueryFilmsArgumentsBuilder, arguments of "Query", "films";
}
impl QueryFilmsArguments {
    /// The value of `first`.
    pub fn first(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("first")
    }
    /// The value of `after`.
    pub fn after(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("after")
    }
    /// The value of `last`.
    pub fn last(&self) -> ::cortenql_module::api::Result<::std::option::Option<i32>> {
        self.0.read("last")
    }
    /// The value of `before`.
    pub fn before(&self) -> ::cortenql_module::api::Result<::std::option::Option<::std::string::String>> {
        self.0.read("before")
    }
}
impl QueryFilmsArgumentsBuilder {
    /// Sets the field `first`.
    pub fn first(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("first", value.into_field());
        self
    }
    /// Sets the field `after`.
    pub fn after(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("after", value.into_field());
        self
    }
    /// Sets the field `last`.
    pub fn last(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<i32>>) -> Self {
        self.0.put("last", value.into_field());
        self
    }
    /// Sets the field `before`.
    pub fn before(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<::std::string::String>>) -> Self {
        self.0.put("before", value.into_field());
        self
    }
}
/// Markers for the fields of [`QueryFilmsArguments`], which name a field in resolvers and selections.
pub mod query_films_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `first` of [`QueryFilmsArguments`](super::QueryFilmsArguments).
        pub First: super::QueryFilmsArguments, "first";
        /// The field `after` of [`QueryFilmsArguments`](super::QueryFilmsArguments).
        pub After: super::QueryFilmsArguments, "after";
        /// The field `last` of [`QueryFilmsArguments`](super::QueryFilmsArguments).
        pub Last: super::QueryFilmsArguments, "last";
        /// The field `before` of [`QueryFilmsArguments`](super::QueryFilmsArguments).
        pub Before: super::QueryFilmsArguments, "before";
    }
}
impl ::cortenql_module::api::input::ConnectionArguments for QueryFilmsArguments {
    fn paging(&self) -> ::cortenql_module::api::Result<::cortenql_module::api::input::Paging> {
        ::std::result::Result::Ok(::cortenql_module::api::input::Paging::Multidirectional {
            first: self.first()?,
            after: self.after()?,
            last: self.last()?,
            before: self.before()?,
        })
    }
}
impl ::cortenql_module::api::reflect::RootObjectField for query::Films {
    type Arguments = QueryFilmsArguments;
    const PATH: &'static [&'static str] = &["films"];
}
impl ::cortenql_module::api::access_check::OwnField for query::Films {
    type Arguments = QueryFilmsArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Films {
    type Query = Query;
    type Arguments = QueryFilmsArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Films {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Films {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.search`.")]
    pub struct QuerySearchArguments = "Query_Search_Arguments", QuerySearchArgumentsBuilder, arguments of "Query", "search";
}
impl QuerySearchArguments {
    /// The value of `filter`.
    pub fn filter(&self) -> ::cortenql_module::api::Result<SearchFilter> {
        self.0.read("filter")
    }
    /// The value of `limit`.
    pub fn limit(&self) -> ::cortenql_module::api::Result<i32> {
        self.0.read("limit")
    }
}
impl QuerySearchArgumentsBuilder {
    /// Sets the field `filter`.
    pub fn filter(mut self, value: impl ::cortenql_module::api::output_value::IntoField<SearchFilter>) -> Self {
        self.0.put("filter", value.into_field());
        self
    }
    /// Sets the field `limit`.
    pub fn limit(mut self, value: impl ::cortenql_module::api::output_value::IntoField<i32>) -> Self {
        self.0.put("limit", value.into_field());
        self
    }
}
/// Markers for the fields of [`QuerySearchArguments`], which name a field in resolvers and selections.
pub mod query_search_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `filter` of [`QuerySearchArguments`](super::QuerySearchArguments).
        pub Filter: super::QuerySearchArguments, "filter";
        /// The field `limit` of [`QuerySearchArguments`](super::QuerySearchArguments).
        pub Limit: super::QuerySearchArguments, "limit";
    }
}
impl ::cortenql_module::api::access_check::OwnField for query::Search {
    type Arguments = QuerySearchArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Search {
    type Query = Query;
    type Arguments = QuerySearchArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Search {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Search {}
impl ::cortenql_module::api::access_check::OwnField for query::Heroes {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Heroes {
    type Query = Query;
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Heroes {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Heroes {}
impl ::cortenql_module::api::reflect::RootObjectField for query::Statistics {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const PATH: &'static [&'static str] = &["statistics"];
}
impl ::cortenql_module::api::access_check::OwnField for query::Statistics {
    type Arguments = ::cortenql_module::api::input::NoArguments;
    const IS_MUTATION: bool = false;
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.echo`.")]
    pub struct QueryEchoArguments = "Query_Echo_Arguments", QueryEchoArgumentsBuilder, arguments of "Query", "echo";
}
impl QueryEchoArguments {
    /// The value of `scalars`.
    pub fn scalars(&self) -> ::cortenql_module::api::Result<::std::option::Option<ScalarsInput>> {
        self.0.read("scalars")
    }
}
impl QueryEchoArgumentsBuilder {
    /// Sets the field `scalars`.
    pub fn scalars(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<ScalarsInput>>) -> Self {
        self.0.put("scalars", value.into_field());
        self
    }
}
/// Markers for the fields of [`QueryEchoArguments`], which name a field in resolvers and selections.
pub mod query_echo_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `scalars` of [`QueryEchoArguments`](super::QueryEchoArguments).
        pub Scalars: super::QueryEchoArguments, "scalars";
    }
}
impl ::cortenql_module::api::reflect::RootObjectField for query::Echo {
    type Arguments = QueryEchoArguments;
    const PATH: &'static [&'static str] = &["echo"];
}
impl ::cortenql_module::api::access_check::OwnField for query::Echo {
    type Arguments = QueryEchoArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Echo {
    type Query = Query;
    type Arguments = QueryEchoArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Echo {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Echo {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.node`.")]
    pub struct QueryNodeArguments = "Query_Node_Arguments", QueryNodeArgumentsBuilder, arguments of "Query", "node";
}
impl QueryNodeArguments {
    #[cfg_attr(not(doctest), doc = "The ID of an object")]
    pub fn id(&self) -> ::cortenql_module::api::Result<::std::string::String> {
        self.0.read("id")
    }
}
impl QueryNodeArgumentsBuilder {
    /// Sets the field `id`.
    pub fn id(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::string::String>) -> Self {
        self.0.put("id", value.into_field());
        self
    }
}
/// Markers for the fields of [`QueryNodeArguments`], which name a field in resolvers and selections.
pub mod query_node_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `id` of [`QueryNodeArguments`](super::QueryNodeArguments).
        pub Id: super::QueryNodeArguments, "id";
    }
}
impl ::cortenql_module::api::access_check::OwnField for query::Node {
    type Arguments = QueryNodeArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Node {
    type Query = Query;
    type Arguments = QueryNodeArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Node {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Node {}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Query.nodes`.")]
    pub struct QueryNodesArguments = "Query_Nodes_Arguments", QueryNodesArgumentsBuilder, arguments of "Query", "nodes";
}
impl QueryNodesArguments {
    #[cfg_attr(not(doctest), doc = "The IDs of objects")]
    pub fn ids(&self) -> ::cortenql_module::api::Result<::std::vec::Vec<::std::string::String>> {
        self.0.read("ids")
    }
}
impl QueryNodesArgumentsBuilder {
    /// Sets the field `ids`.
    pub fn ids(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::vec::Vec<::std::string::String>>) -> Self {
        self.0.put("ids", value.into_field());
        self
    }
}
/// Markers for the fields of [`QueryNodesArguments`], which name a field in resolvers and selections.
pub mod query_nodes_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `ids` of [`QueryNodesArguments`](super::QueryNodesArguments).
        pub Ids: super::QueryNodesArguments, "ids";
    }
}
impl ::cortenql_module::api::access_check::OwnField for query::Nodes {
    type Arguments = QueryNodesArguments;
    const IS_MUTATION: bool = false;
}
impl ::cortenql_module::api::resolver::ResolverField for query::Nodes {
    type Query = Query;
    type Arguments = QueryNodesArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for query::Nodes {}
impl ::cortenql_module::api::resolver::HasObjectValue for query::Nodes {}

::cortenql_module::api::graphql_object! {
    /// The type `Mutation` of the schema.
    pub struct Mutation = "Mutation", MutationBuilder;
}
impl Mutation {
    /// The field `renameFilm`.
    ///
    /// `None` if the value is null or the field failed.
    /// Fails if the field is not there, as when it was not selected.
    pub fn rename_film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.read("renameFilm", ::std::option::Option::None)
    }
    /// Like [`rename_film`](Self::rename_film), but gives the failure if there was one.
    pub fn try_rename_film(&self) -> ::cortenql_module::api::Result<::std::option::Option<Film>> {
        self.0.try_read("renameFilm", ::std::option::Option::None)
    }
}
impl MutationBuilder {
    /// Sets the field `renameFilm`.
    pub fn rename_film(mut self, value: impl ::cortenql_module::api::output_value::IntoField<::std::option::Option<Film>>) -> Self {
        self.0.put("renameFilm", value.into_field());
        self
    }
}
impl ::cortenql_module::api::reflect::Mutation for Mutation {}
/// Markers for the fields of [`Mutation`], which name a field in resolvers and selections.
pub mod mutation {
    ::cortenql_module::api::graphql_fields! {
        /// The field `renameFilm` of [`Mutation`](super::Mutation).
        pub RenameFilm: super::Mutation, "renameFilm" => ::std::option::Option<super::Film>, composite super::Film;
        /// The name of the object type, for selections.
        pub Typename: super::Mutation, "__typename";
    }
}

::cortenql_module::api::graphql_input! {
    #[cfg_attr(not(doctest), doc = "The arguments of `Mutation.renameFilm`.")]
    pub struct MutationRenameFilmArguments = "Mutation_RenameFilm_Arguments", MutationRenameFilmArgumentsBuilder, arguments of "Mutation", "renameFilm";
}
impl MutationRenameFilmArguments {
    /// The value of `input`.
    pub fn input(&self) -> ::cortenql_module::api::Result<RenameFilmInput> {
        self.0.read("input")
    }
}
impl MutationRenameFilmArgumentsBuilder {
    /// Sets the field `input`.
    pub fn input(mut self, value: impl ::cortenql_module::api::output_value::IntoField<RenameFilmInput>) -> Self {
        self.0.put("input", value.into_field());
        self
    }
}
/// Markers for the fields of [`MutationRenameFilmArguments`], which name a field in resolvers and selections.
pub mod mutation_rename_film_arguments {
    ::cortenql_module::api::graphql_fields! {
        /// The field `input` of [`MutationRenameFilmArguments`](super::MutationRenameFilmArguments).
        pub Input: super::MutationRenameFilmArguments, "input";
    }
}
impl ::cortenql_module::api::access_check::OwnField for mutation::RenameFilm {
    type Arguments = MutationRenameFilmArguments;
    const IS_MUTATION: bool = true;
}
impl ::cortenql_module::api::resolver::ResolverField for mutation::RenameFilm {
    type Query = Query;
    type Arguments = MutationRenameFilmArguments;
    const IS_SELECTIVE: bool = false;
}
impl ::cortenql_module::api::resolver::UnbatchedField for mutation::RenameFilm {}
impl ::cortenql_module::api::resolver::MutationField for mutation::RenameFilm {}
