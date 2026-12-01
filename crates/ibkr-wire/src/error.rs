use thiserror::Error;

#[derive(Debug, Error)]
pub enum WireError {
    #[error("frame payload of {0} bytes exceeds MAX_MSG_LEN")]
    FrameTooLarge(usize),
    #[error("truncated data: {0}")]
    Truncated(&'static str),
    #[error("missing field at index {0}")]
    MissingField(usize),
    #[error("invalid field: {0}")]
    InvalidField(String),
}
