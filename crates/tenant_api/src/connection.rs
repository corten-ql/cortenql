use viaduct_engine::api::engine_value::EngineValue;
use viaduct_engine::api::resolved_engine_object_data::EngineObjectDataBuilder;
use viaduct_errors::exceptions::handle_framework_errors;
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};

use crate::context::Context;
use crate::input::ConnectionArguments;
use crate::object::{EngineObjectRef, Object, ObjectBase};
use crate::object_builder::ObjectBuilder;
use crate::output_value::OutputValue;
use crate::reflect::{Connection, Edge};
use crate::support::connection_arguments_support::OffsetLimit;
use crate::support::offset_cursor_codec;

pub const DEFAULT_PAGE_SIZE: i32 = 20;

/// A cursor that stands for a position in a list.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OffsetCursor(pub String);
impl OffsetCursor {
    pub fn from_offset(offset: i32) -> Result<Self, Throwable> {
        offset_cursor_codec::encode(offset).map(Self)
    }
    pub fn to_offset(&self) -> Result<i32, Throwable> {
        offset_cursor_codec::decode(&self.0)
    }
    pub fn is_valid(cursor: &str) -> bool {
        offset_cursor_codec::is_valid(cursor)
    }
}

type Node<C> = <<C as Connection>::Edge as Edge>::Node;

fn invalid(message: String) -> Throwable {
    IllegalArgumentException(message).into()
}

/// Fills in the edges and the page info of a connection. The generated builders of types with
/// `@connection` implement this.
///
/// The functions that take items leave out those for which `build_node` gives `None`. The other
/// items keep the cursor of their position.
pub trait ConnectionBuilder: Sized {
    type Connection: Connection;

    fn object_builder(&mut self) -> &mut ObjectBuilder<Self::Connection>;

    /// Uses edges that already have a cursor.
    fn from_edges(
        mut self,
        edges: Vec<<Self::Connection as Connection>::Edge>,
        has_next_page: bool,
        has_previous_page: bool,
    ) -> Self {
        let builder = self.object_builder();
        let page_info = handle_framework_errors("ConnectionBuilder.fromEdges", || {
            let start_cursor = edges.first().map(|edge| cursor(edge.base())).transpose()?;
            let end_cursor = edges.last().map(|edge| cursor(edge.base())).transpose()?;
            page_info(builder.context(), has_next_page, has_previous_page, [start_cursor, end_cursor])
        });
        builder.put("edges", edges);
        match page_info {
            Ok(page_info) => builder.put("pageInfo", PageInfo(page_info)),
            Err(error) => builder.fail(error),
        }
        self
    }

    /// Uses one page of items that was fetched for the offset and limit of the arguments. Items
    /// after the limit are ignored.
    ///
    /// Fails if the arguments only have `last`, because the offset then depends on the number of
    /// items. Use [`from_slice_at`](Self::from_slice_at) for that.
    fn from_slice<I>(
        mut self,
        arguments: &impl ConnectionArguments,
        items: impl IntoIterator<Item = I>,
        has_next_page: bool,
        build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let offset_limit = arguments.requires_total_count_for_offset_limit().and_then(|requires_total_count| {
            if requires_total_count {
                return Err(invalid(
                    "from_slice cannot resolve the offset for backward pagination with only `last` (no `before`): \
                     the offset depends on the backend's total item count. Resolve the offset with \
                     arguments.to_offset_limit_with_total(total_count, ..) and pass it to from_slice_at."
                        .into(),
                ));
            }
            arguments.to_offset_limit(DEFAULT_PAGE_SIZE)
        });
        match offset_limit {
            Ok(offset_limit) => self.from_slice_at(offset_limit, items, has_next_page, build_node),
            Err(error) => {
                self.object_builder().fail(error);
                self
            }
        }
    }

    /// Like [`from_slice`](Self::from_slice), for an offset that was already determined.
    fn from_slice_at<I>(
        mut self,
        offset_limit: OffsetLimit,
        items: impl IntoIterator<Item = I>,
        has_next_page: bool,
        mut build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let OffsetLimit { offset, limit } = offset_limit;
        let context = self.object_builder().context().clone();
        let build_edges = || {
            if offset < 0 {
                return Err(invalid(format!(
                    "from_slice requires a resolved, non-negative offset, got: {offset}. For backward pagination with \
                     only `last`, resolve it via arguments.to_offset_limit_with_total(total_count, ..) before fetching \
                     the slice."
                )));
            }
            let mut edges = vec![];
            for (position, item) in (offset..).zip(items.into_iter().take(limit.max(0) as usize)) {
                let Some(node) = build_node(item)? else { continue };
                let mut edge = ObjectBuilder::<<Self::Connection as Connection>::Edge>::new(&context);
                edge.put("node", node);
                edge.put("cursor", OffsetCursor::from_offset(position)?.0);
                edges.push(edge.build()?);
            }
            Ok(edges)
        };
        match build_edges() {
            Ok(edges) => self.from_edges(edges, has_next_page, offset > 0),
            Err(error) => {
                self.object_builder().fail(error);
                self
            }
        }
    }

    /// Takes the page that the arguments ask for out of the list of all items. Without a size in the
    /// arguments, a page has `default_page_size` items.
    fn from_list<I>(
        mut self,
        arguments: &impl ConnectionArguments,
        items: Vec<I>,
        default_page_size: i32,
        build_node: impl FnMut(I) -> Result<Option<Node<Self::Connection>>, Throwable>,
    ) -> Self {
        let offset_limit = if default_page_size > 0 {
            arguments.to_offset_limit(default_page_size)
        } else {
            Err(invalid(format!("defaultPageSize must be positive, got: {default_page_size}")))
        };
        let OffsetLimit { offset, limit } = match offset_limit {
            Ok(offset_limit) => offset_limit,
            Err(error) => {
                self.object_builder().fail(error);
                return self;
            }
        };
        let count = items.len() as i64;
        // A negative offset counts from the end.
        let offset = if offset < 0 { (count + i64::from(offset)).max(0) as i32 } else { offset };
        let has_next_page = i64::from(offset) + i64::from(limit) < count;
        let items = items.into_iter().skip(offset as usize);
        self.from_slice_at(OffsetLimit { offset, limit }, items, has_next_page, build_node)
    }
}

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

    fn from_engine(_: &Context, _: &crate::reexports::Type, value: &EngineValue) -> Result<Self, Throwable> {
        Ok(Self(value.clone()))
    }
    fn to_engine(self, _: &Context) -> Result<EngineValue, Throwable> {
        Ok(self.0)
    }
}

fn page_info(
    context: &Context,
    has_next_page: bool,
    has_previous_page: bool,
    cursors: [Option<String>; 2],
) -> Result<EngineValue, Throwable> {
    let [start_cursor, end_cursor] = cursors.map(serde_json::Value::from);
    let mut builder = EngineObjectDataBuilder::from(context.object_type("PageInfo")?);
    builder.put("hasNextPage", serde_json::Value::from(has_next_page));
    builder.put("hasPreviousPage", serde_json::Value::from(has_previous_page));
    builder.put("startCursor", start_cursor).put("endCursor", end_cursor);
    Ok(builder.build().into())
}
