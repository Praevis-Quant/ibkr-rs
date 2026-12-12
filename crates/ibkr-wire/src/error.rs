use thiserror::Error;

#[derive(Debug, Error)]
pub enum WireError {
    #[error("frame payload of {0} bytes exceeds MAX_MSG_LEN")]
    FrameTooLarge(usize),
    #[error("truncated data: {0}")]
    Truncated(&'static str),
    #[error("missing field at index {0}")]
    MissingField(usize),
    #[error("unsupported server version {0}")]
    UnsupportedServerVersion(u32),
    #[error("message {id} legacy request is unavailable at server version {server_version}")]
    LegacyRequestUnavailable { id: u32, server_version: u32 },
    #[error("message {id} needs server version {minimum} for protobuf (negotiated {server_version})")]
    ProtoRequestUnavailable {
        id: u32,
        server_version: u32,
        minimum: u32,
    },
    #[error("expected a legacy field payload")]
    ExpectedLegacyFields,
    #[error("unsupported legacy response ID {0}")]
    UnsupportedLegacyMessage(u32),
    #[error("invalid field: {0}")]
    InvalidField(String),
}
