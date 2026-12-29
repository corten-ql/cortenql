//! The nodes of a list that were loaded at once, see `together`.
//!
//! Usually the response is all that is made of them. But somebody else can read the same nodes: a resolver that requires
//! them, another place of the query, or the usual way if something was not as it should be. They find the data here, so
//! that the resolver is not called twice for a node.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use tokio::sync::SetOnce;

use crate::api::engine_object_data::EngineObjectData;
use crate::runtime::value::Outcome;

type Object = Arc<dyn EngineObjectData>;

/// All that is loaded for one list.
#[derive(Default)]
pub struct LoadedTogether {
    loads: Mutex<Vec<Arc<Load>>>,
}

/// One call of a resolver.
struct Load {
    objects: Vec<Object>,
    /// The places of the objects by their address, once somebody looks for one.
    places: OnceLock<HashMap<usize, usize>>,
    /// Set when it is done, with one for each object, in their order. `None` if the resolver was not called.
    values: SetOnce<Option<Vec<Outcome<Object>>>>,
}
impl Load {
    fn place_of(&self, object: &Object) -> Option<usize> {
        let by_address = || self.objects.iter().enumerate().map(|(place, object)| (address(object), place)).collect();
        self.places.get_or_init(by_address).get(&address(object)).copied()
    }
}

impl LoadedTogether {
    /// Tells everybody that these are going to be loaded. From now on, they wait for it.
    pub fn announce(&self, objects: Vec<Object>) -> Announced {
        let load = Arc::new(Load { objects, places: OnceLock::new(), values: SetOnce::new() });
        self.loads.lock().unwrap_or_else(PoisonError::into_inner).push(load.clone());
        Announced(load)
    }
    /// What was loaded for this object. Waits if that is still going on. `None` if somebody else has to load it.
    pub async fn find(&self, object: &Object) -> Option<Outcome<Object>> {
        let loads = self.loads.lock().unwrap_or_else(PoisonError::into_inner).clone();
        for load in loads {
            let Some(place) = load.place_of(object) else { continue };
            if let Some(values) = load.values.wait().await {
                return Some(values[place].clone());
            }
        }
        None
    }
}

/// A load that others wait for. If it is dropped before it is done, they load the objects themselves.
pub struct Announced(Arc<Load>);
impl Announced {
    /// Gives everybody the values.
    pub fn finish(self, values: Vec<Outcome<Object>>) {
        let _ = self.0.values.set(Some(values));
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
