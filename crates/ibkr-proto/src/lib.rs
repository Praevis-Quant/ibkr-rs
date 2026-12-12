//! Transport-independent protobuf messages for read-only TWS operations.
//!
//! Scalar fields retain presence. These are wire values, so account identifiers
//! and broker messages must be handled as sensitive data by callers.

pub use prost::Message;

include!("read_only.rs");
