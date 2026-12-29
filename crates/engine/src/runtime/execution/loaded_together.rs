//! What was loaded for the objects of a list at once, see `together`.
//!
//! Usually the response is all that is made of it. But somebody else can read the same fields of the same objects: a
//! resolver that requires them, another place of the query, or the usual way if something was not as it should be. They
//! find the values here, so that no resolver is called twice for an object.
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use apollo_compiler::Name;
use tokio::sync::SetOnce;

use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_value::EngineValue;
use crate::api::JsonMap;
use crate::runtime::value::Outcome;

type Object = Arc<dyn EngineObjectData>;
/// One for each object, in their order.
type Values = Arc<[Outcome<EngineValue>]>;

/// All that is loaded below one list.
#[derive(Default)]
pub struct LoadedTogether {
    loads: Mutex<Vec<Arc<Load>>>,
    /// Set when something is not as it should be, so that there will be no answer in one step.
    has_failed: SetOnce<()>,
}

/// What a load gives for each of its objects.
#[derive(Clone, PartialEq)]
pub enum What {
    /// The data of a node.
    Data,
    /// The value of a field with these arguments.
    Field(Name, Arc<JsonMap>),
}

/// One call of a resolver.
struct Load {
    what: What,
    objects: Arc<[Object]>,
    /// The places of the objects by their address, once somebody looks for one.
    places: OnceLock<HashMap<usize, usize>>,
    /// Set when it is done. `None` if the resolver was not called.
    values: SetOnce<Option<Values>>,
}
impl Load {
    fn place_of(&self, object: &Object) -> Option<usize> {
        let by_address = || self.objects.iter().enumerate().map(|(place, object)| (address(object), place)).collect();
        self.places.get_or_init(by_address).get(&address(object)).copied()
    }
}

impl LoadedTogether {
    /// Tells everybody that this is going to be loaded. From now on, they wait for it.
    pub fn announce(&self, what: What, objects: &Arc<[Object]>) -> Announced {
        let (places, values) = (OnceLock::new(), SetOnce::new());
        let load = Arc::new(Load { what, objects: objects.clone(), places, values });
        self.loads.lock().unwrap_or_else(PoisonError::into_inner).push(load.clone());
        Announced(load)
    }
    /// What was loaded for this object. Waits if that is still going on. `None` if somebody else has to load it.
    pub async fn find(&self, what: &What, object: &Object) -> Option<Outcome<EngineValue>> {
        let loads = self.loads.lock().unwrap_or_else(PoisonError::into_inner).clone();
        for load in loads.iter().filter(|load| load.what == *what) {
            let Some(place) = load.place_of(object) else { continue };
            if let Some(values) = load.values.wait().await {
                return Some(values[place].clone());
            }
        }
        None
    }
    /// Tells `failed` if the future gives `None`. Others that are running go on.
    pub async fn watch<T>(&self, future: impl Future<Output = Option<T>>) -> Option<T> {
        let result = future.await;
        if result.is_none() {
            let _ = self.has_failed.set(());
        }
        result
    }
    /// Done as soon as something that is watched has failed.
    pub async fn failed(&self) {
        self.has_failed.wait().await;
    }
    /// Drops everything. A value can refer to the object that this belongs to, and then nothing else frees either.
    pub fn clear(&self) {
        let loads = std::mem::take(&mut *self.loads.lock().unwrap_or_else(PoisonError::into_inner));
        // Dropping them can run code of modules, so not under the lock.
        drop(loads);
    }
}

/// A load that others wait for. If it is dropped before it is done, they load the values themselves.
pub struct Announced(Arc<Load>);
impl Announced {
    /// Gives everybody the values.
    pub fn finish(self, values: Vec<Outcome<EngineValue>>) -> Values {
        let values = Values::from(values);
        let _ = self.0.values.set(Some(values.clone()));
        values
    }
}
impl Drop for Announced {
    fn drop(&mut self) {
        // Does nothing if `finish` was called.
        let _ = self.0.values.set(None);
    }
}

fn address(object: &Object) -> usize {
    Arc::as_ptr(object).cast::<()>() as usize
}
