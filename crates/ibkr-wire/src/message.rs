//! Inbound message envelopes: msg id extraction + payload classification.

use crate::consts::PROTOBUF_MSG_ID_OFFSET;
use crate::error::WireError;
use crate::fields::FieldReader;
use crate::handshake::{check_server_version, CodecMode};

/// Payload of one inbound frame, borrowed from the read buffer.
#[derive(Debug)]
pub enum Payload<'a> {
    /// Legacy NUL-delimited fields.
    Fields(&'a [u8]),
    /// Protobuf-encoded message body.
    Proto(&'a [u8]),
}

/// One decoded inbound envelope.
#[derive(Debug)]
pub struct Envelope<'a> {
    /// Message id as carried on the wire (proto ids include the +200 offset).
    pub raw_msg_id: u32,
    /// Normalized message id (offset removed for protobuf messages).
    pub msg_id: u32,
    pub payload: Payload<'a>,
}

impl<'a> Envelope<'a> {
    pub fn fields(&self) -> Option<FieldReader<'a>> {
        match self.payload {
            Payload::Fields(b) => Some(FieldReader::new(b)),
            Payload::Proto(_) => None,
        }
    }
}

/// Decode a frame payload using the negotiated server version.
///
/// In binary-ID mode the ID identifies the payload encoding, including in
/// mixed sessions. Per-message inbound switch versions remain unverified.
pub fn decode_server_envelope(
    server_version: u32,
    payload: &[u8],
) -> Result<Envelope<'_>, WireError> {
    check_server_version(server_version)?;
    decode_envelope(CodecMode::for_server_version(server_version), payload)
}

/// Decode the envelope of one inbound frame payload.
pub fn decode_envelope(mode: CodecMode, payload: &[u8]) -> Result<Envelope<'_>, WireError> {
    match mode {
        CodecMode::RawIntId => {
            if payload.len() < 4 {
                return Err(WireError::Truncated("frame shorter than msg id"));
            }
            let raw = u32::from_be_bytes([payload[0], payload[1], payload[2], payload[3]]);
            let body = &payload[4..];
            if raw > PROTOBUF_MSG_ID_OFFSET {
                Ok(Envelope {
                    raw_msg_id: raw,
                    msg_id: raw - PROTOBUF_MSG_ID_OFFSET,
                    payload: Payload::Proto(body),
                })
            } else {
                Ok(Envelope { raw_msg_id: raw, msg_id: raw, payload: Payload::Fields(body) })
            }
        }
        CodecMode::AsciiId => {
            let separator = payload.iter().position(|&b| b == 0)
                .ok_or(WireError::Truncated("ASCII message ID requires a NUL terminator"))?;
            let id = std::str::from_utf8(&payload[..separator])
                .ok()
                .and_then(|value| value.parse::<u32>().ok())
                .ok_or_else(|| WireError::InvalidField("invalid ASCII message ID".into()))?;
            let body = &payload[separator + 1..];
            Ok(Envelope { raw_msg_id: id, msg_id: id, payload: Payload::Fields(body) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_int_legacy_fields() {
        let mut buf = 9u32.to_be_bytes().to_vec(); // NEXT_VALID_ID
        buf.extend_from_slice(b"1\x0042\x00");
        let env = decode_envelope(CodecMode::RawIntId, &buf).unwrap();
        assert_eq!(env.msg_id, 9);
        let mut f = env.fields().unwrap();
        assert_eq!(f.next_int().unwrap(), 1); // version
        assert_eq!(f.next_int().unwrap(), 42); // next valid order id
    }

    #[test]
    fn raw_int_proto_detected() {
        let mut buf = 249u32.to_be_bytes().to_vec(); // 49 + 200 = CURRENT_TIME proto
        buf.extend_from_slice(&[0x08, 0x01]); // arbitrary proto-ish bytes
        let env = decode_envelope(CodecMode::RawIntId, &buf).unwrap();
        assert_eq!(env.raw_msg_id, 249);
        assert_eq!(env.msg_id, 49);
        assert!(matches!(env.payload, Payload::Proto(_)));
    }

    #[test]
    fn ascii_id_mode() {
        let env = decode_envelope(CodecMode::AsciiId, b"15\x001\x00DU1234567\x00").unwrap();
        assert_eq!(env.msg_id, 15);
        let mut f = env.fields().unwrap();
        assert_eq!(f.next_int().unwrap(), 1);
        assert_eq!(f.next_str().unwrap(), "DU1234567");
    }
}
