use ibkr_wire::frame::read_frame;
use ibkr_wire::legacy::{decode_legacy_response, LegacyRequest, LegacyResponse};
use ibkr_wire::{decode_envelope, CodecMode, WireError};

// Independently authored synthetic frames, including fixed wire lengths and IDs.
const TIME: &[u8] = b"\x00\x00\x00\x1049\x001\x001796900000\x00";
const ACCOUNTS: &[u8] = b"\x00\x00\x00\x10\x00\x00\x00\x0f1\x00DU1234567\x00";
const NEXT_ID: &[u8] = b"\x00\x00\x00\x09\x00\x00\x00\x091\x0042\x00";
const ERROR_OLD: &[u8] = b"\x00\x00\x00\x164\x002\x00-1\x002104\x00synthetic\x00";
const ERROR_DETAIL: &[u8] = b"\x00\x00\x00\x174\x002\x00-1\x002104\x00synthetic\x00\x00";
const ERROR_TIME: &[u8] = b"\x00\x00\x00\x234\x00-1\x002104\x00synthetic\x00\x001796900000000\x00";
const ERROR_BINARY: &[u8] =
    b"\x00\x00\x00\x25\x00\x00\x00\x04-1\x002104\x00synthetic\x00\x001796900000000\x00";

fn decode_fixture(version: u32, frame: &[u8]) -> LegacyResponse<'_> {
    let (payload, consumed) = read_frame(frame).unwrap().unwrap();
    assert_eq!(consumed, frame.len());
    let envelope = decode_envelope(CodecMode::for_server_version(version), payload).unwrap();
    decode_legacy_response(version, &envelope).unwrap()
}

#[test]
fn requests_match_authored_frames_across_envelope_modes() {
    for version in [100, 200] {
        assert_eq!(
            LegacyRequest::CurrentTime.encode(version).unwrap(),
            b"\x00\x00\x00\x0549\x001\x00"
        );
        assert_eq!(
            LegacyRequest::ManagedAccounts.encode(version).unwrap(),
            b"\x00\x00\x00\x0517\x001\x00"
        );
    }
    for (request, bytes, last_legacy, id) in [
        (
            LegacyRequest::CurrentTime,
            b"\x00\x00\x00\x06\x00\x00\x00\x311\x00",
            212,
            49,
        ),
        (
            LegacyRequest::ManagedAccounts,
            b"\x00\x00\x00\x06\x00\x00\x00\x111\x00",
            206,
            17,
        ),
    ] {
        for version in [201, last_legacy] {
            assert_eq!(request.encode(version).unwrap(), bytes);
        }
        let version = last_legacy + 1;
        assert!(matches!(
            request.encode(version),
            Err(WireError::LegacyRequestUnavailable { id: msg, server_version })
                if msg == id && server_version == version
        ));
    }
    for version in [99, 227] {
        assert!(matches!(
            LegacyRequest::CurrentTime.encode(version),
            Err(WireError::UnsupportedServerVersion(v)) if v == version
        ));
    }
}

#[test]
fn decodes_startup_and_time_fixtures() {
    assert_eq!(
        decode_fixture(200, TIME),
        LegacyResponse::CurrentTime {
            unix_seconds: 1_796_900_000
        }
    );
    let accounts = decode_fixture(201, ACCOUNTS);
    assert_eq!(
        accounts,
        LegacyResponse::ManagedAccounts {
            comma_separated: "DU1234567"
        }
    );
    assert!(!format!("{accounts:?}").contains("DU1234567"));
    assert_eq!(
        decode_fixture(226, NEXT_ID),
        LegacyResponse::NextValidId { order_id: 42 }
    );
}

#[test]
fn decodes_each_error_layout_at_its_boundaries() {
    for (version, fixture, detail, timestamp) in [
        (165, ERROR_OLD, None, None),
        (166, ERROR_DETAIL, Some(""), None),
        (193, ERROR_DETAIL, Some(""), None),
        (194, ERROR_TIME, Some(""), Some(1_796_900_000_000)),
        (200, ERROR_TIME, Some(""), Some(1_796_900_000_000)),
        (201, ERROR_BINARY, Some(""), Some(1_796_900_000_000)),
    ] {
        let response = decode_fixture(version, fixture);
        assert_eq!(
            response,
            LegacyResponse::Error {
                request_or_order_id: -1,
                code: 2104,
                message: "synthetic",
                advanced_reject_json: detail,
                timestamp_millis: timestamp,
            }
        );
        assert!(!format!("{response:?}").contains("synthetic"));
    }
}

#[test]
fn malformed_or_unsupported_responses_fail_explicitly() {
    let decode_ascii = |payload| {
        let envelope = decode_envelope(CodecMode::AsciiId, payload).unwrap();
        decode_legacy_response(200, &envelope)
    };
    assert!(matches!(
        decode_ascii(b"49\x001\x00"),
        Err(WireError::MissingField(1))
    ));
    assert!(matches!(
        decode_ascii(b"49\x001\x0042"),
        Err(WireError::Truncated(_))
    ));
    assert!(matches!(
        decode_ascii(b"49\x001\x0042\x00\x00"),
        Err(WireError::InvalidField(_))
    ));
    assert!(matches!(
        decode_ascii(b"15\x001\x00\xff\x00"),
        Err(WireError::InvalidField(_))
    ));
    assert!(matches!(
        decode_ascii(b"13\x001\x00"),
        Err(WireError::UnsupportedLegacyMessage(13))
    ));
    let error = decode_ascii(b"49\x001\x00private value\x00").unwrap_err();
    assert!(!error.to_string().contains("private value"));

    let payload = [0, 0, 0, 249, 8, 1];
    let envelope = decode_envelope(CodecMode::RawIntId, &payload).unwrap();
    assert!(matches!(
        decode_legacy_response(201, &envelope),
        Err(WireError::ExpectedLegacyFields)
    ));
}
