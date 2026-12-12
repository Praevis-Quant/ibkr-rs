//! Protocol constants.
//!
//! Provenance: values mirror the official IB Python client, API 10.50.01
//! (`ibapi/server_versions.py`, `ibapi/const.py`, `ibapi/common.py`,
//! `ibapi/message.py`). Independently re-derived; no upstream text copied.
//! Re-verify against the upstream mirror on every IB release.

/// Magic prefix sent once, before the first frame of the connection.
pub const API_MAGIC: &[u8; 4] = b"API\0";

/// Oldest server protocol version this client can speak (v100+ framing).
pub const MIN_CLIENT_VER: u32 = 100;

/// Newest server protocol version this client advertises support for.
/// Upstream 10.50.01 advertises 226 (`UNIFIED_VERSION_COND_ORDER_WITH_OVERNIGHT_PARAM`).
/// We advertise the same ceiling; per-feature gates decide what we actually use.
pub const MAX_CLIENT_VER: u32 = 226;

/// Maximum payload size accepted and emitted by this library (16 MiB - 1).
/// The limit is based on the TWS API 10.50.01 SDK message-size observation
/// recorded for the initial wire codec. The four-byte prefix is excluded.
pub const MAX_MSG_LEN: usize = 0x00FF_FFFF;

/// Inbound/outbound protobuf messages carry `legacy_id + PROTOBUF_MSG_ID_OFFSET`.
pub const PROTOBUF_MSG_ID_OFFSET: u32 = 200;

/// At/above this server version, every frame in both directions is prefixed
/// with a 4-byte big-endian message id (raw-int mode). Below it, outbound
/// legacy frames start with the ASCII message id as the first NUL field.
pub const MIN_SERVER_VER_PROTOBUF: u32 = 201;

/// At/above this server version, START_API carries an optional-capabilities field.
pub const MIN_SERVER_VER_OPTIONAL_CAPABILITIES: u32 = 72;

// Legacy error layout and outbound SDK switches observed in TWS API 10.50.01.
// The outbound switches describe the SDK's choice, not Gateway acceptance.
pub(crate) const MIN_SERVER_VER_REJECT_DETAIL: u32 = 166;
pub(crate) const MIN_SERVER_VER_ERROR_TIME: u32 = 194;
pub(crate) const SDK_PROTO_ACCOUNT_REQUESTS: u32 = 207;
pub(crate) const SDK_PROTO_CONTRACT_LOOKUP: u32 = 205;
pub(crate) const SDK_PROTO_MARKET_DATA_TYPE: u32 = 206;
pub(crate) const SDK_PROTO_OPTION_CHAIN: u32 = 212;
pub(crate) const SDK_PROTO_CURRENT_TIME: u32 = 213;
pub(crate) const SDK_PROTO_START_SESSION: u32 = 213;
pub(crate) const SDK_PROTO_STOP_CONTRACT_LOOKUP: u32 = 215;

/// Outbound (client -> gateway) message ids.
pub mod out {
    pub const REQ_EXECUTIONS: u32 = 7;
    pub const REQ_CONTRACT_DATA: u32 = 9;
    pub const REQ_MANAGED_ACCTS: u32 = 17;
    pub const REQ_CURRENT_TIME: u32 = 49;
    pub const REQ_MARKET_DATA_TYPE: u32 = 59;
    pub const REQ_POSITIONS: u32 = 61;
    pub const REQ_ACCOUNT_SUMMARY: u32 = 62;
    pub const CANCEL_ACCOUNT_SUMMARY: u32 = 63;
    pub const CANCEL_POSITIONS: u32 = 64;
    pub const START_API: u32 = 71;
    pub const REQ_SEC_DEF_OPT_PARAMS: u32 = 78;
    pub const CANCEL_CONTRACT_DATA: u32 = 106;
}

/// Inbound (gateway -> client) message ids.
pub mod in_ {
    pub const ERR_MSG: u32 = 4;
    pub const NEXT_VALID_ID: u32 = 9;
    pub const MANAGED_ACCTS: u32 = 15;
    pub const CURRENT_TIME: u32 = 49;
}

/// Human-readable name for a (normalized, non-proto-offset) inbound msg id.
pub fn inbound_msg_name(id: u32) -> &'static str {
    match id {
        1 => "TICK_PRICE",
        2 => "TICK_SIZE",
        3 => "ORDER_STATUS",
        4 => "ERR_MSG",
        5 => "OPEN_ORDER",
        6 => "ACCT_VALUE",
        7 => "PORTFOLIO_VALUE",
        8 => "ACCT_UPDATE_TIME",
        9 => "NEXT_VALID_ID",
        10 => "CONTRACT_DATA",
        11 => "EXECUTION_DATA",
        15 => "MANAGED_ACCTS",
        49 => "CURRENT_TIME",
        _ => "UNKNOWN",
    }
}
