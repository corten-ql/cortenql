//! The greetings: the schema in the folder `schema`, and its resolvers.
//!
//! Every `#[resolver]` in the files below is found by itself, so there is no list of them.
mod hello;
mod starter;

cortenql::module!();
