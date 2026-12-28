//! Connections: lists that clients read page by page, with a cursor for each item.
//!
//! [`ConnectionBuilder`] fills in the `edges` and the `pageInfo` of a connection type. [`OffsetCursor`] is the
//! cursor that it gives to items: their position in the list.
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use cortenql_errors::exceptions::handle_framework_errors;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::api::context::Context;
use crate::api::input::ConnectionArguments;
use crate::api::object::{EngineObjectRef, Object, ObjectBase};
use crate::api::object_builder::ObjectBuilder;
use crate::api::output_value::OutputValue;
use crate::api::reflect::{Connection, Edge};
use crate::api::support::connection_arguments_support::OffsetLimit;
use crate::api::support::offset_cursor_codec;

/// How many items a page has if the arguments do not say. Used by [`ConnectionBuilder::from_slice`].
pub const DEFAULT_PAGE_SIZE: i32 = 20;

/// A cursor that stands for a position in a list, counted from 0. The text is opaque to clients: URL-safe
/// Base64 of `__cortenql:idx:` and the position.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OffsetCursor(pub String);
impl OffsetCursor {
    /// The cursor for the item at this position. Fails with an `IllegalArgumentException` if it is negative.
    pub fn from_offset(offset: i32) -> Result<Self, Throwable> {
        offset_cursor_codec::encode(offset).map(Self)
    }
    /// The position that this cursor stands for. Fails with an `IllegalArgumentException` if the text is not a
    /// cursor of this kind.
    pub fn to_offset(&self) -> Result<i32, Throwable> {
        offset_cursor_codec::decode(&self.0)
    }
    /// Whether the text is a cursor of this kind.
    pub fn is_valid(cursor: &str) -> bool {
        offset_cursor_codec::is_valid(cursor)
    }
}

/// The type of the `node` field of the edges of the connection `C`.
type Node<C> = <<C as Connection>::Edge as Edge>::Node;

fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// Fills in the edges and the page info of a connection. The generated builders of types with
/// `@connection` implement this, so import the trait to call its methods on them.
///
/// There is one method for each way a resolver gets its items:
///
/// - [`from_list`](Self::from_list): the resolver has all items, and the builder takes the page out of them.
/// - [`from_slice`](Self::from_slice): the resolver fetched only the page, for the offset and limit of the
///   arguments.
/// - [`from_edges`](Self::from_edges): the resolver made the edges and their cursors itself.
///
/// The functions that take items leave out those for which `build_node` gives `None`. The other
/// items keep the cursor of their position. If a page has only such items, the page info has the cursors of the first and
/// last one, so that the client can go on to the next page. A page without any items has no cursors, so it says that there
/// is no next or previous page. None of the methods fails: as with other builders, an error is
/// kept and `build()` returns it.
///
/// ```no_run
/// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
/// #[resolver]
/// async fn all_characters_connection(
///     ctx: FieldContext<query::AllCharactersConnection>,
///     characters: &Characters,
/// ) -> FieldResult<query::AllCharactersConnection> {
///     CharactersConnection::builder(&ctx)
///         .from_list(ctx.arguments(), characters.all(), DEFAULT_PAGE_SIZE, |(id, name)| {
///             Character::builder(&ctx).id(GlobalID::new(id)).name(name).build().map(Some)
///         })
///         .build()
///         .map(Some)
/// }
/// # fn main() {}
/// ```
pub trait ConnectionBuilder: Sized {
    /// The connection type that this builder builds.
    type Connection: Connection;

    /// The builder of the connection object, which the methods of this trait write to.
    fn object_builder(&mut self) -> &mut ObjectBuilder<Self::Connection>;

    /// Uses edges that already have a cursor. The start and end cursor of the page info are those of the first
    /// and last edge. Without edges there is no next page, because there is no cursor to ask for it with.
    ///
    /// `build()` fails if an edge has no cursor.
    fn from_edges(
        mut self,
        edges: Vec<<Self::Connection as Connection>::Edge>,
        has_next_page: bool,
        has_previous_page: bool,
    ) -> Self {
        let page = page_of_edges(edges, has_next_page, has_previous_page);
        put_page(self.object_builder(), page);
        self
    }

    /// Uses one page of items that was fetched for the offset and limit of the arguments, with a default page
    /// size of [`DEFAULT_PAGE_SIZE`]. Items after the limit are ignored. There is a previous page if the offset is
    /// not 0.
    ///
    /// `build()` fails if the arguments are invalid, or if they only have `last`, because the offset then depends
    /// on the number of items. Use [`from_slice_at`](Self::from_slice_at) for that.
    fn from_slice<I>(
        mut self,
        arguments: &impl ConnectionArguments,
        items: impl IntoIterator<Item = I>,
        has_next_page: bool,
        build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let offset_limit = match offset_limit_without_total(arguments) {
            Ok(offset_limit) => offset_limit,
            Err(error) => {
                self.object_builder().fail(error);
                return self;
            }
        };
        self.from_slice_at(offset_limit, items, has_next_page, build_node)
    }

    /// Like [`from_slice`](Self::from_slice), for an offset that was already determined, for example with
    /// `to_offset_limit_with_total` of the arguments. `build()` fails if the offset is negative.
    fn from_slice_at<I>(
        mut self,
        offset_limit: OffsetLimit,
        items: impl IntoIterator<Item = I>,
        has_next_page: bool,
        build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let context = self.object_builder().context().clone();
        let page = build_page(&context, offset_limit, items, has_next_page, build_node);
        put_page(self.object_builder(), page);
        self
    }

    /// Takes the page that the arguments ask for out of the list of all items, and works out whether there is a
    /// next and a previous page. Without a size in the arguments, a page has `default_page_size` items.
    ///
    /// `build()` fails if the arguments are invalid or if `default_page_size` is not positive.
    fn from_list<I>(
        mut self,
        arguments: &impl ConnectionArguments,
        items: Vec<I>,
        default_page_size: i32,
        build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let count = i32::try_from(items.len()).unwrap_or(i32::MAX);
        let OffsetLimit { offset, limit } = match arguments.to_offset_limit_with_total(count, default_page_size) {
            Ok(offset_limit) => offset_limit,
            Err(error) => {
                self.object_builder().fail(error);
                return self;
            }
        };
        let has_next_page = i64::from(offset) + i64::from(limit) < i64::from(count);
        let items = items.into_iter().skip(offset as usize);
        self.from_slice_at(OffsetLimit { offset, limit }, items, has_next_page, build_node)
    }
}

/// One page of a connection, before it is written to the builder.
struct Page<C: Connection> {
    edges: Vec<C::Edge>,
    has_next_page: bool,
    has_previous_page: bool,
    start_cursor: Option<String>,
    end_cursor: Option<String>,
}

/// The offset and limit of the arguments for a page that was already fetched. Fails if the arguments are invalid, or if
/// the offset depends on the number of all items.
fn offset_limit_without_total(arguments: &impl ConnectionArguments) -> Result<OffsetLimit, Throwable> {
    if arguments.requires_total_count_for_offset_limit()? {
        return Err(invalid(
            "from_slice cannot resolve the offset for backward pagination with only `last` (no `before`): \
             the offset depends on the backend's total item count. Resolve the offset with \
             arguments.to_offset_limit_with_total(total_count, ..) and pass it to from_slice_at."
                .into(),
        ));
    }
    arguments.to_offset_limit(DEFAULT_PAGE_SIZE)
}

/// Builds the nodes and the edges of a page. Fails if the offset is negative or if `build_node` fails.
fn build_page<C: Connection, I>(
    context: &Context,
    OffsetLimit { offset, limit }: OffsetLimit,
    items: impl IntoIterator<Item = I>,
    has_next_page: bool,
    mut build_node: impl FnMut(I) -> Result<Option<Node<C>>, Throwable>,
) -> Result<Page<C>, Throwable> {
    if offset < 0 {
        return Err(invalid(format!(
            "from_slice requires a resolved, non-negative offset, got: {offset}. For backward pagination with \
             only `last`, resolve it via arguments.to_offset_limit_with_total(total_count, ..) before fetching \
             the slice."
        )));
    }
    let mut edges = vec![];
    let mut cursors_without_node = vec![];
    let items = items.into_iter().take(limit.max(0) as usize);
    for (position, item) in (offset..=i32::MAX).zip(items) {
        let node = build_node(item)?;
        let cursor = OffsetCursor::from_offset(position)?.0;
        match node {
            Some(node) => edges.push(build_edge::<C>(context, node, cursor)?),
            None => cursors_without_node.push(cursor),
        }
    }
    let has_previous_page = offset > 0;
    if !edges.is_empty() {
        return page_of_edges(edges, has_next_page, has_previous_page);
    }
    // Without a cursor, the client could not ask for the other pages.
    let has_cursors = !cursors_without_node.is_empty();
    Ok(Page {
        edges,
        has_next_page: has_cursors && has_next_page,
        has_previous_page: has_cursors && has_previous_page,
        start_cursor: cursors_without_node.first().cloned(),
        end_cursor: cursors_without_node.last().cloned(),
    })
}

/// An edge with its two fields.
fn build_edge<C: Connection>(context: &Context, node: Node<C>, cursor: String) -> Result<C::Edge, Throwable> {
    let mut edge = ObjectBuilder::<C::Edge>::new(context);
    edge.put("node", node);
    edge.put("cursor", cursor);
    edge.build()
}

/// The page with these edges. Its cursors are those of the first and the last edge. Fails if one of them has none.
fn page_of_edges<C: Connection>(
    edges: Vec<C::Edge>,
    has_next_page: bool,
    has_previous_page: bool,
) -> Result<Page<C>, Throwable> {
    handle_framework_errors("ConnectionBuilder.fromEdges", || {
        let start_cursor = edges.first().map(|edge| cursor(edge.base())).transpose()?;
        let end_cursor = edges.last().map(|edge| cursor(edge.base())).transpose()?;
        // Without a cursor, the client could not ask for the next page.
        let has_next_page = has_next_page && !edges.is_empty();
        Ok(Page { edges, has_next_page, has_previous_page, start_cursor, end_cursor })
    })
}

/// Sets the edges and the page info of a connection. If there is no page, `build()` fails with its error.
fn put_page<C: Connection>(builder: &mut ObjectBuilder<C>, page: Result<Page<C>, Throwable>) {
    let page = match page {
        Ok(page) => page,
        Err(error) => return builder.fail(error),
    };
    let page_info = page_info(builder.context(), &page);
    builder.put("edges", page.edges);
    match page_info {
        Ok(page_info) => builder.put("pageInfo", PageInfo(page_info)),
        Err(error) => builder.fail(error),
    }
}

/// The cursor of an edge that was built. Fails if the edge has none.
fn cursor(edge: &ObjectBase) -> Result<String, Throwable> {
    let cursor = match edge.engine_object() {
        EngineObjectRef::Data(data) => data.as_sync().map(|data| data.get_or_null("cursor")).transpose()?,
        _ => None,
    };
    let cursor = cursor.and_then(|cursor| cursor.to_json()?.as_str().map(str::to_owned));
    cursor.ok_or_else(|| invalid("Cursor not found in edge".into()))
}

/// `PageInfo` is a type of the schema, so there is no Rust type for it here.
struct PageInfo(EngineValue);
impl OutputValue for PageInfo {
    type NonNull = Self;

    fn from_engine(_: &Context, _: &crate::api::reexports::Type, value: &EngineValue) -> Result<Self, Throwable> {
        Ok(Self(value.clone()))
    }
    fn to_engine(self, _: &Context) -> Result<EngineValue, Throwable> {
        Ok(self.0)
    }
}

/// The `PageInfo` object of a page.
fn page_info<C: Connection>(context: &Context, page: &Page<C>) -> Result<EngineValue, Throwable> {
    let mut builder = EngineObjectDataBuilder::from(context.object_type("PageInfo")?);
    builder.put("hasNextPage", serde_json::Value::from(page.has_next_page));
    builder.put("hasPreviousPage", serde_json::Value::from(page.has_previous_page));
    builder.put("startCursor", serde_json::Value::from(page.start_cursor.clone()));
    builder.put("endCursor", serde_json::Value::from(page.end_cursor.clone()));
    Ok(builder.into_object().into())
}
