use ibkr_wire::consts::MAX_MSG_LEN;
use ibkr_wire::frame::read_frame;
use ibkr_wire::legacy::{decode_legacy_response, LegacyResponse};
use ibkr_wire::protobuf::ProtoRequest;
use ibkr_wire::{decode_server_envelope, Payload, WireError};

#[test]
fn each_request_uses_its_own_send_gate_and_id() {
    for (request, gate, normalized_id, raw_id) in [
        (ProtoRequest::Executions, 201, 7, 207),
        (ProtoRequest::ContractDetails, 205, 9, 209),
        (ProtoRequest::MarketDataType, 206, 59, 259),
        (ProtoRequest::ManagedAccounts, 207, 17, 217),
        (ProtoRequest::AccountSummary, 207, 62, 262),
        (ProtoRequest::StopAccountSummary, 207, 63, 263),
        (ProtoRequest::Positions, 207, 61, 261),
        (ProtoRequest::StopPositions, 207, 64, 264),
        (ProtoRequest::OptionChain, 212, 78, 278),
        (ProtoRequest::CurrentTime, 213, 49, 249),
        (ProtoRequest::StartSession, 213, 71, 271),
        (ProtoRequest::StopContractDetails, 215, 106, 306),
    ] {
        let mut frame = b"prefix".to_vec();
        assert!(matches!(
            request.write_frame(gate - 1, &mut frame, b""),
            Err(WireError::ProtoRequestUnavailable { id, server_version, minimum })
                if id == normalized_id && server_version == gate - 1 && minimum == gate
        ));
        assert_eq!(frame, b"prefix");
        for version in [gate, gate + 1] {
            frame.truncate(6);
            request.write_frame(version, &mut frame, b"").unwrap();
            let (payload, consumed) = read_frame(&frame[6..]).unwrap().unwrap();
            assert_eq!(consumed, 8);
            let envelope = decode_server_envelope(version, payload).unwrap();
            assert_eq!(envelope.raw_msg_id, raw_id);
            assert_eq!(envelope.msg_id, normalized_id);
            assert!(matches!(envelope.payload, Payload::Proto(b"")));
        }
    }
}

#[test]
fn protobuf_frame_checks_the_body_and_id_size_before_appending() {
    let mut body = vec![0; MAX_MSG_LEN - 4];
    let mut buffer = Vec::new();
    ProtoRequest::Executions
        .write_frame(201, &mut buffer, &body)
        .unwrap();
    let (payload, consumed) = read_frame(&buffer).unwrap().unwrap();
    assert_eq!(consumed, MAX_MSG_LEN + 4);
    assert_eq!(&payload[..4], b"\x00\x00\x00\xcf");
    assert_eq!(&payload[4..], body);

    body.push(0);
    assert!(matches!(
        ProtoRequest::Executions.write_frame(201, &mut buffer, &body),
        Err(WireError::FrameTooLarge(size)) if size == MAX_MSG_LEN + 1
    ));
    assert_eq!(buffer.len(), consumed);
    assert!(matches!(
        ProtoRequest::Executions.write_frame(227, &mut buffer, b""),
        Err(WireError::UnsupportedServerVersion(227))
    ));
}

#[test]
fn incoming_binary_envelopes_preserve_mixed_encodings_and_unknown_ids() {
    let legacy = b"\x00\x00\x00\x091\x0042\x00";
    let envelope = decode_server_envelope(207, legacy).unwrap();
    assert_eq!(
        decode_legacy_response(207, &envelope).unwrap(),
        LegacyResponse::NextValidId { order_id: 42 }
    );
    let proto = b"\x00\x00\x00\xd7\x0a\x09DU1234567";
    let envelope = decode_server_envelope(207, proto).unwrap();
    assert_eq!(envelope.msg_id, 15);
    assert!(matches!(envelope.payload, Payload::Proto(body) if body == &proto[4..]));
    assert!(decode_server_envelope(200, proto).is_err());
    let envelope = decode_server_envelope(201, b"\x00\x00\x03\xe7\x08\x01").unwrap();
    assert_eq!(envelope.msg_id, 799);
    assert!(matches!(envelope.payload, Payload::Proto(b"\x08\x01")));
}

#[test]
fn nonempty_body_is_appended_without_a_legacy_separator() {
    let mut bytes = Vec::new();
    ProtoRequest::StartSession
        .write_frame(213, &mut bytes, b"\x08\x2a")
        .unwrap();
    assert_eq!(bytes, b"\x00\x00\x00\x06\x00\x00\x01\x0f\x08\x2a");
}
