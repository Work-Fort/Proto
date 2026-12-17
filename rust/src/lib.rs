//! WorkFort shared Protobuf bindings and deterministic `snake_case`
//! ProtoJSON wire helpers.
//!
//! Generated messages live under [`workfort`] (for example
//! [`workfort::flow::v1::ScheduleFired`]). Use the [`wire`] module to encode
//! and decode them, and to wrap them in Standard Webhooks envelopes.

#![forbid(unsafe_code)]

#[allow(clippy::all, missing_docs, rustdoc::all)]
#[rustfmt::skip]
mod gen;

pub use gen::workfort;

pub mod wire;

/// Re-exported well-known types (`Struct`, `Value`, `ListValue`,
/// `Timestamp`, `Duration`) with ProtoJSON serde support.
pub use pbjson_types;
