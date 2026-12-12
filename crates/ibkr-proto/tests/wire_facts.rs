use ibkr_proto::{
    AccountValue, ExecutionCriteria, ExecutionFees, Instrument, InstrumentDetails, Message,
    OptionChain, Position, QueryContractDetails, QueryExecutions, QueryTime, ServerError,
};

#[test]
fn empty_request_and_explicit_scalar_presence() {
    assert_eq!(QueryTime {}.encode_to_vec(), b"");
    let payload = b"\x08\x00\x18\x00\x22\x00";
    let error = ServerError::decode(payload.as_slice()).unwrap();
    assert_eq!(error.request_or_order_id, Some(0));
    assert_eq!(error.timestamp_millis, None);
    assert_eq!(error.code, Some(0));
    assert_eq!(error.text.as_deref(), Some(""));
    assert_eq!(error.encode_to_vec(), payload);
}

#[test]
fn account_summary_and_positions_preserve_exact_text() {
    let summary =
        AccountValue::decode(b"\x08\x09\x12\x09DU1234567\x22\x040.10".as_slice()).unwrap();
    assert_eq!(summary.request_id, Some(9));
    assert_eq!(summary.account_id.as_deref(), Some("DU1234567"));
    assert_eq!(summary.value.as_deref(), Some("0.10"));

    let position = Position::decode(b"\x12\x02\x08\x2a\x1a\x031.5".as_slice()).unwrap();
    assert_eq!(position.instrument.unwrap().contract_id, Some(42));
    assert_eq!(position.quantity.as_deref(), Some("1.5"));
}

#[test]
fn nested_requests_and_packed_dates_use_the_observed_tags() {
    let lookup = QueryContractDetails {
        request_id: Some(7),
        instrument: Some(Instrument {
            contract_id: Some(42),
            ..Default::default()
        }),
    };
    assert_eq!(lookup.encode_to_vec(), b"\x08\x07\x12\x02\x08\x2a");

    let query = QueryExecutions {
        request_id: Some(7),
        criteria: Some(ExecutionCriteria {
            dates: vec![5, 6],
            ..Default::default()
        }),
    };
    assert_eq!(query.encode_to_vec(), b"\x08\x07\x12\x04\x4a\x02\x05\x06");
}

#[test]
fn fee_fixed64_and_option_chain_packed_fixed64() {
    let fees =
        ExecutionFees::decode(b"\x0a\x01X\x11\x00\x00\x00\x00\x00\x00\xf8\x3f".as_slice()).unwrap();
    assert_eq!(fees.execution_id.as_deref(), Some("X"));
    assert_eq!(fees.commission_and_fees, Some(1.5));

    let chain =
        OptionChain::decode(b"\x32\x03JAN\x3a\x08\x00\x00\x00\x00\x00\x00\x59\x40".as_slice())
            .unwrap();
    assert_eq!(chain.expirations, ["JAN"]);
    assert_eq!(chain.strikes, [100.0]);
}

#[test]
fn contract_identifiers_encode_in_key_order() {
    let mut details = InstrumentDetails::default();
    details.security_ids.insert("B".into(), "2".into());
    details.security_ids.insert("A".into(), "1".into());
    let payload = b"\x8a\x01\x06\x0a\x01A\x12\x011\x8a\x01\x06\x0a\x01B\x12\x012";
    assert_eq!(details.encode_to_vec(), payload);
    assert_eq!(
        InstrumentDetails::decode(payload.as_slice()).unwrap(),
        details
    );
}
