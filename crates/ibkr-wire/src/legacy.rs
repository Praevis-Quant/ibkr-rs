//! Typed, read-only messages using the legacy field layout.

use crate::consts::{
    in_, out, MAX_CLIENT_VER, MIN_CLIENT_VER, MIN_SERVER_VER_ERROR_TIME,
    MIN_SERVER_VER_REJECT_DETAIL, SDK_PROTO_CURRENT_TIME, SDK_PROTO_MANAGED_ACCOUNTS,
};
use crate::fields::FieldReader;
use crate::handshake::build_legacy_frame;
use crate::{CodecMode, Envelope, Payload, WireError};

/// An explicit request for a read-only legacy response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegacyRequest {
    CurrentTime,
    ManagedAccounts,
}

impl LegacyRequest {
    /// Build a complete length-prefixed frame for the negotiated server version.
    ///
    /// From the version where the reference SDK switches this request to
    /// protobuf, return an unsupported error. Gateway behavior for legacy
    /// requests above that threshold still needs verification.
    pub fn encode(self, server_version: u32) -> Result<Vec<u8>, WireError> {
        check_version(server_version)?;
        let (id, protobuf_switch) = match self {
            Self::CurrentTime => (out::REQ_CURRENT_TIME, SDK_PROTO_CURRENT_TIME),
            Self::ManagedAccounts => (out::REQ_MANAGED_ACCTS, SDK_PROTO_MANAGED_ACCOUNTS),
        };
        if server_version >= protobuf_switch {
            return Err(WireError::LegacyRequestUnavailable { id, server_version });
        }
        build_legacy_frame(CodecMode::for_server_version(server_version), id, b"1\0")
    }
}

/// A decoded legacy response. Text borrows the payload and retains wire escaping.
/// Account lists and error text can be sensitive.
#[derive(PartialEq, Eq)]
pub enum LegacyResponse<'a> {
    CurrentTime {
        unix_seconds: i64,
    },
    ManagedAccounts {
        comma_separated: &'a str,
    },
    NextValidId {
        order_id: i64,
    },
    Error {
        request_or_order_id: i64,
        code: i32,
        message: &'a str,
        advanced_reject_json: Option<&'a str>,
        timestamp_millis: Option<i64>,
    },
}

impl std::fmt::Debug for LegacyResponse<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CurrentTime { unix_seconds } => formatter
                .debug_struct("CurrentTime")
                .field("unix_seconds", unix_seconds)
                .finish(),
            Self::ManagedAccounts { .. } => formatter
                .debug_struct("ManagedAccounts")
                .finish_non_exhaustive(),
            Self::NextValidId { order_id } => formatter
                .debug_struct("NextValidId")
                .field("order_id", order_id)
                .finish(),
            Self::Error { code, .. } => formatter
                .debug_struct("Error")
                .field("code", code)
                .finish_non_exhaustive(),
        }
    }
}

/// Decode a known response from an envelope parsed using the same server version.
///
/// A legacy response can arrive in either envelope mode. The envelope's payload
/// variant determines the encoding. Each field in the known layout must end
/// in NUL, and additional fields are rejected.
pub fn decode_legacy_response<'a>(
    server_version: u32,
    envelope: &Envelope<'a>,
) -> Result<LegacyResponse<'a>, WireError> {
    check_version(server_version)?;
    let Payload::Fields(body) = envelope.payload else {
        return Err(WireError::ExpectedLegacyFields);
    };
    let id = envelope.msg_id;
    if !matches!(
        id,
        in_::CURRENT_TIME | in_::MANAGED_ACCTS | in_::NEXT_VALID_ID | in_::ERR_MSG
    ) {
        return Err(WireError::UnsupportedLegacyMessage(id));
    }
    if !body.is_empty() && !body.ends_with(&[0]) {
        return Err(WireError::Truncated("unterminated legacy response field"));
    }

    let mut fields = FieldReader::new(body);
    if id != in_::ERR_MSG || server_version < MIN_SERVER_VER_ERROR_TIME {
        read_integer::<u32>(&mut fields, "message version")?;
    }

    let response = match id {
        in_::CURRENT_TIME => LegacyResponse::CurrentTime {
            unix_seconds: read_integer(&mut fields, "Unix time")?,
        },
        in_::MANAGED_ACCTS => LegacyResponse::ManagedAccounts {
            comma_separated: fields.next_str()?,
        },
        in_::NEXT_VALID_ID => LegacyResponse::NextValidId {
            order_id: read_integer(&mut fields, "order ID")?,
        },
        _ => LegacyResponse::Error {
            request_or_order_id: read_integer(&mut fields, "request or order ID")?,
            code: read_integer(&mut fields, "error code")?,
            message: fields.next_str()?,
            advanced_reject_json: (server_version >= MIN_SERVER_VER_REJECT_DETAIL)
                .then(|| fields.next_str())
                .transpose()?,
            timestamp_millis: (server_version >= MIN_SERVER_VER_ERROR_TIME)
                .then(|| read_integer(&mut fields, "error timestamp"))
                .transpose()?,
        },
    };
    if fields.next_bytes().is_some() {
        return Err(WireError::InvalidField(
            "extra legacy response fields".into(),
        ));
    }
    Ok(response)
}

fn check_version(server_version: u32) -> Result<(), WireError> {
    if (MIN_CLIENT_VER..=MAX_CLIENT_VER).contains(&server_version) {
        Ok(())
    } else {
        Err(WireError::UnsupportedServerVersion(server_version))
    }
}

fn read_integer<T: std::str::FromStr>(
    fields: &mut FieldReader<'_>,
    field_name: &'static str,
) -> Result<T, WireError> {
    fields
        .next_str()?
        .parse()
        .map_err(|_| WireError::InvalidField(format!("invalid {field_name}")))
}
