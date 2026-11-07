//! Parts of the tenant API that do not depend on the types of a schema. Upstream, its Kotlin and
//! Java versions share them.
//!
//! Variables need no normalization here, since values are converted when they are put into a map.
pub mod connection_arguments_support;
pub mod input_data_validator;
pub mod input_type_factory;
pub mod node_batch;
pub mod offset_cursor_codec;
pub mod overlay_engine_object_data;
pub mod unique_key_partition;

#[cfg(test)]
mod tests;
