//! Version-gated framing for protobuf bodies encoded by the caller.

use crate::consts::{
    out, MIN_SERVER_VER_PROTOBUF, PROTOBUF_MSG_ID_OFFSET, SDK_PROTO_ACCOUNT_REQUESTS,
    SDK_PROTO_CONTRACT_LOOKUP, SDK_PROTO_CURRENT_TIME, SDK_PROTO_MARKET_DATA_TYPE,
    SDK_PROTO_OPTION_CHAIN, SDK_PROTO_START_SESSION, SDK_PROTO_STOP_CONTRACT_LOOKUP,
};
use crate::frame::write_frame_parts;
use crate::handshake::check_server_version;
use crate::WireError;

/// Outbound read-only requests with a known protobuf send gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtoRequest {
    StartSession,
    CurrentTime,
    ManagedAccounts,
    AccountSummary,
    StopAccountSummary,
    Positions,
    StopPositions,
    Executions,
    ContractDetails,
    StopContractDetails,
    OptionChain,
    MarketDataType,
}

impl ProtoRequest {
    fn wire_spec(self) -> (u32, u32) {
        match self {
            Self::StartSession => (out::START_API, SDK_PROTO_START_SESSION),
            Self::CurrentTime => (out::REQ_CURRENT_TIME, SDK_PROTO_CURRENT_TIME),
            Self::ManagedAccounts => (out::REQ_MANAGED_ACCTS, SDK_PROTO_ACCOUNT_REQUESTS),
            Self::AccountSummary => (out::REQ_ACCOUNT_SUMMARY, SDK_PROTO_ACCOUNT_REQUESTS),
            Self::StopAccountSummary => (out::CANCEL_ACCOUNT_SUMMARY, SDK_PROTO_ACCOUNT_REQUESTS),
            Self::Positions => (out::REQ_POSITIONS, SDK_PROTO_ACCOUNT_REQUESTS),
            Self::StopPositions => (out::CANCEL_POSITIONS, SDK_PROTO_ACCOUNT_REQUESTS),
            Self::Executions => (out::REQ_EXECUTIONS, MIN_SERVER_VER_PROTOBUF),
            Self::ContractDetails => (out::REQ_CONTRACT_DATA, SDK_PROTO_CONTRACT_LOOKUP),
            Self::StopContractDetails => {
                (out::CANCEL_CONTRACT_DATA, SDK_PROTO_STOP_CONTRACT_LOOKUP)
            }
            Self::OptionChain => (out::REQ_SEC_DEF_OPT_PARAMS, SDK_PROTO_OPTION_CHAIN),
            Self::MarketDataType => (out::REQ_MARKET_DATA_TYPE, SDK_PROTO_MARKET_DATA_TYPE),
        }
    }

    /// Append one length-prefixed protobuf frame to `buf`.
    ///
    /// The caller supplies the body encoded with the corresponding schema and
    /// validates its fields. This layer checks the negotiated version and frame
    /// size before appending bytes. The SDK's send gate is a distinct check
    /// from support for binary message IDs.
    pub fn write_frame(
        self,
        server_version: u32,
        buf: &mut Vec<u8>,
        encoded_body: &[u8],
    ) -> Result<(), WireError> {
        check_server_version(server_version)?;
        let (id, minimum) = self.wire_spec();
        if server_version < minimum {
            return Err(WireError::ProtoRequestUnavailable {
                id,
                server_version,
                minimum,
            });
        }
        let raw_id = (id + PROTOBUF_MSG_ID_OFFSET).to_be_bytes();
        write_frame_parts(buf, &[&raw_id, encoded_body])
    }
}
