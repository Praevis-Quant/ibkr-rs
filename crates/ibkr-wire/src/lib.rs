//! # ibkr-wire
//!
//! Sans-IO implementation of the Interactive Brokers TWS API wire protocol:
//! framing, the legacy NUL-delimited field codec, the connection handshake,
//! and message envelopes for legacy and protobuf payloads.
//!
//! This crate performs no I/O. Callers own the socket (blocking or async) and
//! feed byte buffers through the pure codec functions, which makes the
//! protocol layer trivially testable against captured wire fixtures.
//!
//! This is an independent implementation informed by observing the protocol
//! as spoken by the official IB clients. It contains no Interactive Brokers
//! source code. Not affiliated with Interactive Brokers Group, Inc.

pub mod consts;
pub mod error;
pub mod fields;
pub mod frame;
pub mod handshake;
pub mod legacy;
pub mod message;
pub mod protobuf;

pub use error::WireError;
pub use handshake::{client_hello, parse_server_hello, start_api, CodecMode, ServerHello};
pub use message::{decode_envelope, decode_server_envelope, Envelope, Payload};
