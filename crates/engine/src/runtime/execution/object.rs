//! The objects of an operation, and the values of their fields.
//!
//! An [`Object`] has a [`Cell`] for each field that somebody wants, with one place for the value and one for the
//! result of the access check. [`Object::add`] is how work starts: it takes a demand, makes cells for the fields in the
//! plan of the demand, and starts those that are new. If a field is there already, only what is wanted below it is
//! passed on. So it does not matter how often or when a field is asked for. It is resolved once, and everybody waits
//! for the same cell.
use std::fmt;
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use apollo_compiler::ast::Type;
use apollo_compiler::collections::HashMap;
use apollo_compiler::schema::ExtendedType;
use cortenql_errors::error::Error;
use tokio::sync::SetOnce;

use crate::api::caller::Caller;
use crate::api::checker_executor::CheckerType;
use crate::api::checker_result::CheckerResult;
use crate::api::engine_object_data::{EngineObject, GraphQLObjectType};
use crate::api::engine_value::EngineValue;
use crate::api::result_path::ResultPath;
use crate::runtime::execution::check::CheckToStart;
use crate::runtime::execution::demand::{Demand, Key, ObjectPlan, PlannedField};
use crate::runtime::execution::operation::Operation;
use crate::runtime::execution::reference::{as_node, as_object_data, is_reference};
use crate::runtime::execution::{internal_error, reference, resolve};
use crate::runtime::value::Outcome;

/// What a field or an item of a list resolved to.
#[derive(Clone)]
pub enum Resolved {
    /// The value was null.
    Null,
    /// A field of a mutation that did not run, because one before it failed.
    Skipped,
    /// A scalar or an enum value, which is not coerced yet. It is the `raw` of the field.
    Leaf,
    /// An object. It may still have to be loaded.
    Object(Object),
    /// The items of a list, each with its own value or failure.
    List(Arc<[Outcome<FieldValue>]>),
}

/// The value of a field or of an item.
#[derive(Clone)]
pub struct FieldValue {
    /// The value in the shape of the type.
    pub resolved: Resolved,
    /// The value as the resolver or the object around it gave it.
    pub raw: EngineValue,
    /// Why there is no value, if a resolver left it out. The client gets a null, but an access check must not take it
    /// for one.
    pub missing: Option<Error>,
}
impl From<Resolved> for FieldValue {
    fn from(resolved: Resolved) -> Self {
        Self { resolved, raw: EngineValue::Null, missing: None }
    }
}
impl FieldValue {
    /// Asks for more of the objects in the value.
    fn add(&self, demand: &Arc<Demand>) -> Outcome<()> {
        match &self.resolved {
            Resolved::Object(object) => object.add(demand),
            Resolved::List(items) => items.iter().flatten().try_for_each(|item| item.add(demand)),
            Resolved::Null | Resolved::Skipped | Resolved::Leaf => Ok(()),
        }
    }
}

/// Where the result of an access check goes.
pub type CheckSlot = SetOnce<Outcome<CheckerResult>>;

/// An access check that only runs if somebody has to know the result.
struct Guard {
    /// Whether there is a check in the schema.
    exists: bool,
    slot: OnceLock<Arc<CheckSlot>>,
}
impl Guard {
    fn new(exists: bool) -> Self {
        Self { exists, slot: OnceLock::new() }
    }
    /// The slot to put the result into, for the first one who asks.
    fn claim(&self) -> Option<Arc<CheckSlot>> {
        let slot = Arc::new(CheckSlot::new());
        self.slot.set(slot.clone()).ok().map(|()| slot)
    }
    /// Waits for the result. `None` if there is no check.
    async fn result(&self) -> Outcome<Option<CheckerResult>> {
        if !self.exists {
            return Ok(None);
        }
        // Nobody may read the value as if it was allowed.
        let slot = self.slot.get().ok_or_else(|| internal_error("The access check was not started"))?;
        slot.wait().await.clone().map(Some)
    }
}

/// The value of a field of an object, and the result of its access check.
pub struct Cell {
    value: SetOnce<Outcome<FieldValue>>,
    /// What was asked for below the field, but not passed on to the value yet.
    below: Mutex<Vec<Arc<Demand>>>,
    guard: Guard,
}
impl Cell {
    fn new(field: &PlannedField) -> Self {
        let below = if field.below.is_empty() { Vec::new() } else { vec![field.below.clone()] };
        // With wrong arguments there is no value to guard, and a check could not be called with them.
        let guard = Guard::new(field.is_guarded && field.failure.is_none());
        Self { value: SetOnce::new(), below: Mutex::new(below), guard }
    }
    /// Waits for the value.
    pub async fn value(&self) -> &Outcome<FieldValue> {
        self.value.wait().await
    }
    /// The value if it is there, did not fail and has no access check.
    pub fn unguarded_value(&self) -> Option<&FieldValue> {
        self.value.get().filter(|_| !self.guard.exists)?.as_ref().ok()
    }
    /// Waits for the result of the access check of the field. `None` if it has none. The type of the value can have
    /// another one.
    pub async fn check(&self) -> Outcome<Option<CheckerResult>> {
        self.guard.result().await
    }
    /// Asks for more below the field.
    pub fn add_below(&self, demand: &Arc<Demand>) -> Outcome<()> {
        if demand.is_empty() {
            return Ok(());
        }
        let mut below = lock(&self.below);
        let Some(value) = self.value.get() else {
            below.push(demand.clone());
            return Ok(());
        };
        drop(below);
        value.as_ref().map_or(Ok(()), |value| value.add(demand))
    }
    /// Sets the value, after what is below it was started. So whoever sees an object also finds its fields.
    pub fn set(&self, mut value: Outcome<FieldValue>) {
        loop {
            let mut below = lock(&self.below);
            let demands = std::mem::take(&mut *below);
            if demands.is_empty() || value.is_err() {
                let _ = self.value.set(value);
                return;
            }
            drop(below);
            let started = value.as_ref().map_or(Ok(()), |value| demands.iter().try_for_each(|it| value.add(it)));
            value = started.and(value);
        }
    }
}

/// One of the cells of an object. Cheap to clone. The cells for a demand are made together, so they are in one block.
#[derive(Clone)]
pub struct CellRef {
    block: Arc<[Cell]>,
    index: usize,
}
impl Deref for CellRef {
    type Target = Cell;
    fn deref(&self) -> &Cell {
        &self.block[self.index]
    }
}

/// An object of an operation. Cheap to clone; the clones are the same object.
#[derive(Clone)]
pub struct Object {
    inner: Arc<Inner>,
}

/// A pointer to an object that does not keep it. An object has its fields, so they must not keep it in turn.
#[derive(Clone, Default)]
pub struct WeakObject {
    inner: Weak<Inner>,
}
impl WeakObject {
    /// The object. Fails if its operation is over.
    pub fn upgrade(&self) -> Outcome<Object> {
        let inner = self.inner.upgrade();
        inner.map(|inner| Object { inner }).ok_or_else(|| crate::runtime::value::cancellation("The operation is over"))
    }
}

/// How an operation comes to an object.
pub struct NewObject {
    /// The type of the object.
    pub object_type: GraphQLObjectType,
    /// Where the object is in the response.
    pub path: ResultPath,
    /// The operation that the object is in.
    pub operation: Arc<Operation>,
    /// What the passive fields are read from. It can be a reference that has to be loaded.
    pub source: EngineValue,
    /// The field that leads to the object. `None` for the root of an operation.
    pub from: Option<FromField>,
    /// The resolver that is responsible for the object, or that started the operation.
    pub caller: Option<Arc<Caller>>,
}
/// A field that leads to an object.
#[derive(Clone)]
pub struct FromField {
    /// The object with the field.
    pub object: WeakObject,
    /// The field.
    pub field: Arc<PlannedField>,
    /// Whether a resolver gave the object, or one around it. A field that it leaves out is reported then.
    pub is_from_resolver: bool,
}

struct Inner {
    new: NewObject,
    /// Set once the reference is loaded, or at once if it is not a reference. Null if there turned out to be no object.
    source: SetOnce<Outcome<EngineValue>>,
    /// The ID of the node, if a reference to a root field led to one.
    node_id: OnceLock<String>,
    is_loading: AtomicBool,
    guard: Guard,
    state: Mutex<State>,
}
#[derive(Default)]
struct State {
    /// The cells for the first demand. Most objects have no others.
    first: Option<PlannedCells>,
    /// The cells that later demands added.
    others: HashMap<Key, CellRef>,
    /// What was asked for, so that it is only added once.
    demands: Vec<Arc<Demand>>,
}

/// A cell for each field of a plan, in the same order.
struct PlannedCells {
    plan: Arc<ObjectPlan>,
    block: Arc<[Cell]>,
}
impl State {
    fn cell(&self, key: &Key) -> Option<CellRef> {
        let first = self.first.as_ref();
        let of_first = first.and_then(|PlannedCells { plan, block }| {
            plan.index.get(key).map(|index| CellRef { block: block.clone(), index: *index })
        });
        of_first.or_else(|| self.others.get(key).cloned())
    }
}

impl Object {
    /// An object whose fields nobody has asked for yet.
    pub fn new(new: NewObject) -> Self {
        let source = SetOnce::new();
        if !is_reference(&new.source) {
            let _ = source.set(Ok(new.source.clone()));
        }
        let checkers = &new.operation.request.dispatcher_registry.type_checkers;
        let guard = Guard::new(checkers.contains_key(new.object_type.name.as_str()));
        let (is_loading, state) = (AtomicBool::new(false), Mutex::default());
        Self { inner: Arc::new(Inner { new, source, node_id: OnceLock::new(), is_loading, guard, state }) }
    }

    /// The type of the object.
    pub fn object_type(&self) -> &GraphQLObjectType {
        &self.inner.new.object_type
    }
    /// The operation that the object is in.
    pub fn operation(&self) -> &Arc<Operation> {
        &self.inner.new.operation
    }
    /// Where the object is in the response.
    pub fn path(&self) -> &ResultPath {
        &self.inner.new.path
    }
    /// The field that leads to the object.
    pub fn from(&self) -> Option<&FromField> {
        self.inner.new.from.as_ref()
    }
    /// Whether a resolver gave the object, or one around it. A field that it leaves out is reported then.
    pub fn is_from_resolver(&self) -> bool {
        self.from().is_some_and(|from| from.is_from_resolver)
    }
    /// The resolver that is responsible for the object, or that started the operation.
    pub fn caller(&self) -> Option<&Arc<Caller>> {
        self.inner.new.caller.as_ref()
    }
    /// A pointer that does not keep the object.
    pub fn downgrade(&self) -> WeakObject {
        WeakObject { inner: Arc::downgrade(&self.inner) }
    }
    /// The value that a resolver gave for the object. It can be a reference.
    pub fn given_source(&self) -> &EngineValue {
        &self.inner.new.source
    }
    /// Waits until the object is loaded, and gives what its passive fields are read from. Null if there is no object.
    pub async fn source(&self) -> &Outcome<EngineValue> {
        self.inner.source.wait().await
    }
    /// The same if it is there already.
    pub fn loaded_source(&self) -> Option<&Outcome<EngineValue>> {
        self.inner.source.get()
    }
    /// The ID of the object, if a reference led to a node.
    pub fn node_id(&self) -> Option<&str> {
        as_node(self.given_source()).map(|node| node.id.as_str()).or(self.inner.node_id.get().map(String::as_str))
    }
    /// Remembers that the reference led to this node.
    pub fn set_node_id(&self, id: &str) {
        let _ = self.inner.node_id.set(id.to_owned());
    }
    /// Waits for the result of the access check of the type. `None` if it has none, or if there is no object: then there
    /// is nothing to guard, and the check may have failed for that.
    pub async fn check(&self) -> Outcome<Option<CheckerResult>> {
        // The root of an operation is not guarded.
        if !self.inner.guard.exists || self.from().is_none() || matches!(self.source().await, Ok(EngineValue::Null)) {
            return Ok(None);
        }
        self.inner.guard.result().await
    }

    /// The cell of a field. Fails if nobody asked for the field, which is a mistake in the engine.
    pub fn cell(&self, key: &Key) -> Outcome<CellRef> {
        let missing = || internal_error(format!("{}.{} was not asked for", self.object_type().name, key.name));
        lock(&self.inner.state).cell(key).ok_or_else(missing)
    }

    /// Asks for fields of the object. Starts those that nobody has asked for before.
    ///
    /// When this returns, all cells are there, so that others can wait for them.
    pub fn add(&self, demand: &Arc<Demand>) -> Outcome<()> {
        let request = &self.operation().request;
        let is_query = self.from().is_none() && request.is_query_type(&self.object_type().name);
        let plan = match is_query {
            true => self.operation().with_expected(demand).plan(request, self.object_type())?,
            false => demand.plan(request, self.object_type())?,
        };
        let is_serial = request.is_serial(&self.object_type().name);
        let fields = Vec::with_capacity(plan.fields.len());
        let mut new = AddedFields { demand: demand.clone(), fields, checks: Vec::new() };
        let mut known = Vec::new();
        let mut state = lock(&self.inner.state);
        if state.demands.iter().any(|known| Arc::ptr_eq(known, demand)) {
            return Ok(());
        }
        state.demands.push(demand.clone());
        let is_first = state.first.is_none();
        if is_first {
            let block = plan.fields.iter().map(|field| Cell::new(field)).collect();
            state.first = Some(PlannedCells { plan: plan.clone(), block });
        }
        for field in plan.fields.iter().filter(|field| !field.is_for_later) {
            let found = state.cell(&field.key);
            let is_new = is_first || found.is_none();
            let cell = found.unwrap_or_else(|| {
                let cell = CellRef { block: [Cell::new(field)].into(), index: 0 };
                state.others.insert(field.key.clone(), cell.clone());
                cell
            });
            // Those of a mutation start when it is their turn.
            if let Some(check) = field.check.as_ref().filter(|_| !is_serial) {
                let slot = cell.guard.claim();
                let place = || resolve::place_of_field(self, field, self.operation());
                new.checks.extend(slot.map(|slot| CheckToStart::new(check, place(), CheckerType::Field, slot)));
            }
            let field = FieldToStart { field: field.clone(), cell };
            if is_new { &mut new.fields } else { &mut known }.push(field);
        }
        drop(state);
        // First of all, because what starts below can read these fields at once.
        for FieldToStart { field, cell } in known {
            cell.add_below(&field.below)?;
        }
        if let (Some(check), Some(from)) = (&plan.check, self.from()) {
            let slot = self.inner.guard.claim();
            let place = || resolve::place_of_object(self, from);
            new.checks.extend(slot.map(|slot| CheckToStart::new(check, place(), CheckerType::Type, slot)));
        }
        if !self.path().level().is_multiple_of(LEVELS_PER_STACK) || self.from().is_none() {
            return self.start(new, is_serial);
        }
        // Objects are in objects, as deep as the client wants.
        let object = self.clone();
        self.operation().scope.spawn_task(async move {
            if let Err(failure) = object.start(new, is_serial) {
                log::error!("The fields of {object:?} could not be started: {failure:?}");
            }
        });
        Ok(())
    }

    fn start(&self, new: AddedFields, is_serial: bool) -> Outcome<()> {
        let AddedFields { demand, fields, checks } = new;
        self.load();
        checks.into_iter().for_each(CheckToStart::start);
        if is_serial {
            return resolve::start_serially(self, &demand, fields);
        }
        let is_active = |it: &mut FieldToStart| resolve::is_active(self, &it.field);
        let mut passive = fields;
        for FieldToStart { field, cell } in passive.extract_if(.., is_active).collect::<Vec<_>>() {
            resolve::start(self, field, cell);
        }
        if !passive.is_empty() {
            self.operation().scope.begin(resolve::read_all(self.clone(), passive));
        }
        Ok(())
    }

    /// Starts the access check of a field, unless it runs already. `operation` has the query type that it reads.
    pub fn start_field_check(&self, field: &Arc<PlannedField>, cell: &Cell, operation: &Arc<Operation>) {
        let Some(check) = &field.check else { return };
        if let Some(slot) = cell.guard.claim() {
            CheckToStart::new(check, resolve::place_of_field(self, field, operation), CheckerType::Field, slot).start();
        }
    }

    /// Forgets the fields, so that objects that refer to each other are freed.
    pub fn clear(&self) {
        let state = std::mem::take(&mut *lock(&self.inner.state));
        // Dropping it can run code of modules, so not under the lock.
        drop(state);
    }

    /// Loads the object if it is a reference, unless that was started before.
    fn load(&self) {
        if self.loaded_source().is_some() || self.inner.is_loading.swap(true, Ordering::AcqRel) {
            return;
        }
        let object = self.clone();
        self.operation().scope.begin(async move {
            let source = reference::load(&object).await;
            let _ = object.inner.source.set(source);
        });
    }

    /// The object that a field of this one leads to.
    fn below(&self, field: &Arc<PlannedField>, operation: &Arc<Operation>, new: BelowField) -> Self {
        let BelowField { object_type, source, path } = new;
        let registry = &operation.request.dispatcher_registry;
        let node = as_node(&source).map(|node| node.object_type().name.clone());
        let is_from_resolver = match &node {
            Some(node) => registry.node_resolvers.contains_key(node.as_str()),
            None => field.resolver.is_some(),
        };
        let is_from_resolver = is_from_resolver || self.is_from_resolver();
        let caller = node.and_then(|node| operation.request.node_caller(&node));
        let caller = caller.or_else(|| field.resolver.as_ref().map(|resolver| resolver.caller.clone()));
        let caller = caller.or_else(|| resolve::caller_at(self, field));
        let from = FromField { object: self.downgrade(), field: field.clone(), is_from_resolver };
        Self::new(NewObject { object_type, path, operation: operation.clone(), source, from: Some(from), caller })
    }
}

/// How many levels of nested objects are executed on one stack.
pub const LEVELS_PER_STACK: usize = 16;

/// What an [`Object::add`] has to start.
struct AddedFields {
    demand: Arc<Demand>,
    fields: Vec<FieldToStart>,
    checks: Vec<CheckToStart>,
}

/// A field that nobody has asked for before, with its cell.
pub struct FieldToStart {
    /// The field.
    pub field: Arc<PlannedField>,
    /// Its cell.
    pub cell: CellRef,
}

/// An object below a field.
struct BelowField {
    object_type: GraphQLObjectType,
    source: EngineValue,
    path: ResultPath,
}

/// Gives the value of a field the shape of its type.
pub struct ValueBuilder<'a> {
    /// The object with the field.
    pub object: &'a Object,
    /// The field.
    pub field: &'a Arc<PlannedField>,
    /// The operation for what is below the field.
    pub operation: &'a Arc<Operation>,
}
impl ValueBuilder<'_> {
    /// Fails if a list type has a value that is not a list, if the value of an abstract type is not an object, or if
    /// that object's type is not a possible type of the abstract type. A wrong item only fails itself.
    ///
    /// `path` gives the place in the response, which most values do not need.
    pub fn build(&self, ty: &Type, raw: EngineValue, path: &dyn Fn() -> ResultPath) -> Outcome<FieldValue> {
        let resolved = match (&raw, ty) {
            (EngineValue::Null, _) => Resolved::Null,
            (EngineValue::List(items), Type::List(item_type) | Type::NonNullList(item_type)) => {
                let path = path();
                let build = |(index, item): (usize, &EngineValue)| match FailedItem::of(item) {
                    Some(failure) => Err(failure),
                    None => self.build(item_type, item.clone(), &|| path.segment(index)),
                };
                Resolved::List(items.iter().enumerate().map(build).collect())
            }
            (_, Type::List(_) | Type::NonNullList(_)) => {
                return Err(Error::message(format!("Expected data to be an Iterable, was {}.", kind_of(&raw))));
            }
            (_, Type::Named(name) | Type::NonNullNamed(name)) => {
                let schema = self.operation.request.active_schema.schema();
                let object_type = match schema.types.get(name) {
                    Some(ExtendedType::Object(object_type)) => object_type.clone(),
                    Some(abstract_type @ (ExtendedType::Interface(_) | ExtendedType::Union(_))) => {
                        self.object_type_of(name, abstract_type.is_union(), &raw)?
                    }
                    _ => return Ok(FieldValue { resolved: Resolved::Leaf, raw, missing: None }),
                };
                let below = BelowField { object_type, source: raw.clone(), path: path() };
                Resolved::Object(self.object.below(self.field, self.operation, below))
            }
        };
        Ok(FieldValue { resolved, raw, missing: None })
    }

    /// The object type of a value whose field has the interface or union `name` as its type.
    fn object_type_of(&self, name: &str, is_union: bool, value: &EngineValue) -> Outcome<GraphQLObjectType> {
        let Some(data) = as_object_data(value) else {
            return Err(Error::message(match is_union {
                true => {
                    format!("Invariant: expected engine result to be an `EngineObjectData` for union  named `{name}`. ")
                }
                false => format!(
                    "Invariant: expected engine result to be an `EngineObjectData` for interface named `{name}`."
                ),
            }));
        };
        let request = &self.operation.request;
        let schema = request.active_schema.schema();
        let object_name = &data.object_type().name;
        let object_type = schema.get_object(object_name).filter(|_| schema.is_subtype(name, object_name));
        object_type.cloned().ok_or_else(|| {
            let is_visible = request.scoped_schema.schema().get_object(object_name).is_some();
            // A client must not learn the name of a type that its scope hides.
            let found = if is_visible { format!(" '{object_name}'") } else { String::new() };
            Error::message(format!("Runtime Object type{found} is not a possible type for '{name}'."))
        })
    }
}

/// An item of a list that could not be made. The other items stay.
pub(crate) struct FailedItem {
    failure: Error,
}
impl FailedItem {
    /// The value to put into the list.
    pub fn value(failure: Error) -> EngineValue {
        EngineValue::Opaque(Arc::new(Self { failure }))
    }
    fn of(value: &EngineValue) -> Option<Error> {
        let EngineValue::Opaque(value) = value else { return None };
        value.downcast_ref().map(|Self { failure }| failure.clone())
    }
}

/// Names the kind of a value, for error messages.
fn kind_of(value: &EngineValue) -> &'static str {
    match value {
        EngineValue::Null => "null",
        EngineValue::Scalar(_) => "a scalar",
        EngineValue::List(_) => "a list",
        EngineValue::Object(_) => "an object",
        EngineValue::NodeReference(_) => "a node reference",
        EngineValue::RootFieldReference(_) => "a root field reference",
        EngineValue::Opaque(_) => "an opaque value",
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does not show the fields, which may go on for long.
impl fmt::Debug for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Object({}, {})", self.object_type().name, self.path())
    }
}
