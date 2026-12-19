//! Objects as resolvers and checkers see them, on top of the engine's result stores.
//!
//! Two kinds of `EngineObjectData` are made here:
//!
//! - `lazy`: references that a resolver returns in place of an object. `NodeEngineObjectDataImpl`
//!   stands for a node with a known id, and `ObjectRootFieldReference` for the value of a root field.
//!   The engine resolves them when it reaches the field that returned them; a read from one waits for
//!   that.
//! - `sync`: `SyncProxyEngineObjectData`, a finished copy of the selections that a resolver or
//!   checker required. `sync::Reader` makes it from an `ObjectEngineResult` once the fields are there.
//!
//! The data flows in a circle. A resolver returns a value, possibly a reference from `lazy`.
//! `execution::field_resolver` stores it in the `ObjectEngineResult` of the parent object and resolves
//! the reference. When another resolver requires those fields, `sync::Reader` reads them from the same
//! store and hands them to it. So each field is resolved once, whoever asks for it.
pub(crate) mod lazy;
pub(crate) mod sync;
