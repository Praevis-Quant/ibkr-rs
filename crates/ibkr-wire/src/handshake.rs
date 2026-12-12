//! Connection handshake and post-handshake codec mode.
//!
//! Sequence (client side):
//! 1. TCP connect to TWS/Gateway.
//! 2. Send `API\0` magic + one frame containing `v{MIN}..{MAX}[ connect-options]`.
//! 3. Receive one frame: two fields, `server_version` and `connection_time`.
//! 4. Send START_API (msg 71): version=2, client_id, optional-capabilities.
//! 5. Gateway responds with MANAGED_ACCTS (15) and NEXT_VALID_ID (9), plus
//!    informational ERR_MSG (4) bulletins about data-farm connectivity.

use crate::consts::{
    API_MAGIC, MAX_CLIENT_VER, MIN_CLIENT_VER, MIN_SERVER_VER_OPTIONAL_CAPABILITIES,
    MIN_SERVER_VER_PROTOBUF, out,
};
use crate::error::WireError;
use crate::fields::{push_field, push_int_field, FieldReader};
use crate::frame::write_frame;

/// How message ids are carried on the wire, decided by the negotiated server version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecMode {
    /// server_version < 201: outbound legacy frames start with the ASCII msg id
    /// as the first NUL field; inbound frames likewise.
    AsciiId,
    /// server_version >= 201: every frame in both directions is prefixed with a
    /// 4-byte big-endian msg id. Ids > 200 carry protobuf payloads.
    RawIntId,
}

impl CodecMode {
    pub fn for_server_version(v: u32) -> Self {
        if v >= MIN_SERVER_VER_PROTOBUF {
            CodecMode::RawIntId
        } else {
            CodecMode::AsciiId
        }
    }
}

pub(crate) fn check_server_version(server_version: u32) -> Result<(), WireError> {
    if (MIN_CLIENT_VER..=MAX_CLIENT_VER).contains(&server_version) {
        Ok(())
    } else {
        Err(WireError::UnsupportedServerVersion(server_version))
    }
}

/// Bytes to send immediately after TCP connect: magic + version-range frame.
pub fn client_hello(connect_options: Option<&str>) -> Result<Vec<u8>, WireError> {
    let mut range = format!("v{MIN_CLIENT_VER}..{MAX_CLIENT_VER}");
    if let Some(opts) = connect_options {
        range.push(' ');
        range.push_str(opts);
    }
    let mut out = Vec::with_capacity(4 + 4 + range.len());
    out.extend_from_slice(API_MAGIC);
    write_frame(&mut out, range.as_bytes())?;
    Ok(out)
}

/// Parsed server hello.
#[derive(Debug, Clone)]
pub struct ServerHello {
    pub server_version: u32,
    pub connection_time: String,
}

impl ServerHello {
    pub fn codec_mode(&self) -> CodecMode {
        CodecMode::for_server_version(self.server_version)
    }
}

/// Parse the first frame the server sends (two fields: version, connection time).
pub fn parse_server_hello(payload: &[u8]) -> Result<ServerHello, WireError> {
    let mut r = FieldReader::new(payload);
    let server_version = u32::try_from(r.next_int()?)
        .map_err(|_| WireError::InvalidField("server version is outside the u32 range".into()))?;
    let connection_time = r.next_str()?.to_owned();
    Ok(ServerHello { server_version, connection_time })
}

/// Build a complete outbound legacy frame: msg id (per codec mode) + body fields.
pub fn build_legacy_frame(
    mode: CodecMode,
    msg_id: u32,
    body: &[u8],
) -> Result<Vec<u8>, WireError> {
    let mut payload = Vec::with_capacity(body.len() + 8);
    match mode {
        CodecMode::RawIntId => payload.extend_from_slice(&msg_id.to_be_bytes()),
        CodecMode::AsciiId => push_int_field(&mut payload, msg_id as i64)?,
    }
    payload.extend_from_slice(body);
    let mut framed = Vec::with_capacity(payload.len() + 4);
    write_frame(&mut framed, &payload)?;
    Ok(framed)
}

/// Build the START_API frame (legacy field encoding).
///
/// Upstream also offers a protobuf START_API once the server supports it; the
/// legacy encoding remains accepted and is what we send from the probe harness.
/// TODO(proto): protobuf StartApiRequest path.
pub fn start_api(
    mode: CodecMode,
    server_version: u32,
    client_id: i64,
    optional_capabilities: &str,
) -> Result<Vec<u8>, WireError> {
    const VERSION: i64 = 2;
    let mut body = Vec::new();
    push_int_field(&mut body, VERSION)?;
    push_int_field(&mut body, client_id)?;
    if server_version >= MIN_SERVER_VER_OPTIONAL_CAPABILITIES {
        push_field(&mut body, optional_capabilities)?;
    }
    build_legacy_frame(mode, out::START_API, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_bytes_exact() {
        let bytes = client_hello(None).unwrap();
        // "v100..226" is 9 bytes
        let mut expected = b"API\0".to_vec();
        expected.extend_from_slice(&9u32.to_be_bytes());
        expected.extend_from_slice(b"v100..226");
        assert_eq!(bytes, expected);
    }

    #[test]
    fn server_hello_parses() {
        let hello = parse_server_hello(b"226\x0020260830 15:04:11 EST\x00").unwrap();
        assert_eq!(hello.server_version, 226);
        assert_eq!(hello.connection_time, "20260830 15:04:11 EST");
        assert_eq!(hello.codec_mode(), CodecMode::RawIntId);
    }

    #[test]
    fn start_api_ascii_mode() {
        // Pre-protobuf server (e.g. v178): ASCII msg id, three body fields.
        let f = start_api(CodecMode::AsciiId, 178, 42, "").unwrap();
        let expected_payload = b"71\x002\x0042\x00\x00";
        let mut expected = (expected_payload.len() as u32).to_be_bytes().to_vec();
        expected.extend_from_slice(expected_payload);
        assert_eq!(f, expected);
    }

    #[test]
    fn start_api_raw_int_mode() {
        // Modern server (>= 201): 4-byte BE msg id, then fields (no ASCII id).
        let f = start_api(CodecMode::RawIntId, 226, 42, "").unwrap();
        let mut expected_payload = 71u32.to_be_bytes().to_vec();
        expected_payload.extend_from_slice(b"2\x0042\x00\x00");
        let mut expected = (expected_payload.len() as u32).to_be_bytes().to_vec();
        expected.extend_from_slice(&expected_payload);
        assert_eq!(f, expected);
    }
}
