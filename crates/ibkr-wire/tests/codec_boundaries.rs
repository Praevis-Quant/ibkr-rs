use ibkr_wire::consts::{
    MAX_MSG_LEN, MIN_SERVER_VER_OPTIONAL_CAPABILITIES, MIN_SERVER_VER_PROTOBUF,
    PROTOBUF_MSG_ID_OFFSET,
};
use ibkr_wire::fields::{push_field, push_int_field, FieldReader};
use ibkr_wire::frame::{read_frame, write_frame};
use ibkr_wire::{decode_envelope, parse_server_hello, start_api, CodecMode, Payload, WireError};

fn sample_bytes(seed: u32, length: usize) -> Vec<u8> {
    let mut state = seed;
    (0..length)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect()
}

#[test]
fn generated_payloads_round_trip_at_every_split() {
    for length in 0..=256 {
        let payload = sample_bytes(length as u32, length);
        let mut frames = Vec::new();
        write_frame(&mut frames, &payload).unwrap();
        let boundary = frames.len();
        write_frame(&mut frames, b"following frame").unwrap();

        for split in 0..boundary {
            assert!(
                read_frame(&frames[..split]).unwrap().is_none(),
                "{length}/{split}"
            );
        }
        assert_eq!(
            read_frame(&frames).unwrap(),
            Some((payload.as_slice(), boundary))
        );
        assert_eq!(
            read_frame(&frames[boundary..]).unwrap(),
            Some((b"following frame".as_slice(), 19))
        );
    }
}

#[test]
fn frame_limit_is_inclusive_and_rejection_does_not_append() {
    let mut payload = vec![0xA5; MAX_MSG_LEN];
    let mut frames = Vec::new();
    write_frame(&mut frames, &payload).unwrap();
    let boundary = MAX_MSG_LEN + 4;
    assert!(read_frame(&frames[..boundary - 1]).unwrap().is_none());
    assert_eq!(
        read_frame(&frames).unwrap(),
        Some((payload.as_slice(), boundary))
    );

    payload.push(0);
    assert!(
        matches!(write_frame(&mut frames, &payload), Err(WireError::FrameTooLarge(n)) if n == MAX_MSG_LEN + 1)
    );
    assert_eq!(frames.len(), boundary);

    for length in [MAX_MSG_LEN as u32 + 1, u32::MAX] {
        let header = length.to_be_bytes();
        assert!(read_frame(&header[..3]).unwrap().is_none());
        assert!(
            matches!(read_frame(&header), Err(WireError::FrameTooLarge(n)) if n == length as usize)
        );
    }
}

#[test]
fn arbitrary_bytes_match_framing_and_field_invariants() {
    for seed in 0..1024 {
        let mut bytes = sample_bytes(seed, (seed % 129) as usize);
        // Keep both random declared lengths and small prefixes that can finish.
        if seed % 2 == 0 && bytes.len() >= 4 {
            bytes[..4].copy_from_slice(&(seed % 160).to_be_bytes());
        }
        let declared = bytes
            .get(..4)
            .map(|p| u32::from_be_bytes(p.try_into().unwrap()) as usize);
        match (declared, read_frame(&bytes)) {
            (Some(n), Ok(Some((payload, consumed)))) => {
                assert!(n <= MAX_MSG_LEN);
                assert_eq!(payload, &bytes[4..consumed]);
                assert_eq!(consumed, n + 4);
            }
            (Some(n), Err(WireError::FrameTooLarge(size))) => {
                assert_eq!(size, n);
                assert!(n > MAX_MSG_LEN);
            }
            (Some(n), Ok(None)) => assert!(n <= MAX_MSG_LEN && bytes.len() < n + 4),
            (None, Ok(None)) => {}
            other => panic!("unexpected framing result for seed {seed}: {other:?}"),
        }

        let mut expected = bytes.split_inclusive(|&byte| byte == 0);
        let mut fields = FieldReader::new(&bytes);
        for part in &mut expected {
            assert_eq!(
                fields.next_bytes(),
                Some(part.strip_suffix(&[0]).unwrap_or(part))
            );
        }
        assert_eq!(fields.next_bytes(), None);
    }
}

#[test]
fn field_values_round_trip_and_embedded_nuls_leave_buffer_unchanged() {
    for seed in 0..128 {
        let value: String = sample_bytes(seed, seed as usize)
            .into_iter()
            .map(|byte| char::from(b' ' + byte % 95))
            .collect();
        let mut fields = Vec::new();
        push_field(&mut fields, &value).unwrap();
        for index in 0..=value.len() {
            let mut invalid = value.clone();
            invalid.insert(index, '\0');
            assert!(matches!(
                push_field(&mut fields, &invalid),
                Err(WireError::InvalidField(_))
            ));
            assert_eq!(fields.len(), value.len() + 1);
        }
        for number in [i64::MIN, -1, 0, i64::MAX] {
            push_int_field(&mut fields, number).unwrap();
        }
        let mut reader = FieldReader::new(&fields);
        assert_eq!(reader.next_str().unwrap(), value);
        for number in [i64::MIN, -1, 0, i64::MAX] {
            assert_eq!(reader.next_int().unwrap(), number);
        }
        assert!(matches!(reader.next_str(), Err(WireError::MissingField(5))));
    }
    assert!(matches!(
        FieldReader::new(b"\xff\0").next_str(),
        Err(WireError::InvalidField(_))
    ));
    assert!(matches!(
        FieldReader::new(b"9223372036854775808\0").next_int(),
        Err(WireError::InvalidField(_))
    ));
}

#[test]
fn version_and_envelope_boundaries() {
    let binary = MIN_SERVER_VER_PROTOBUF;
    for (version, mode) in [
        (binary - 1, CodecMode::AsciiId),
        (binary, CodecMode::RawIntId),
        (binary + 1, CodecMode::RawIntId),
    ] {
        let hello = format!("{version}\0synthetic time\0");
        assert_eq!(
            parse_server_hello(hello.as_bytes()).unwrap().codec_mode(),
            mode
        );
    }
    for version in [
        b"-1\0synthetic time\0".as_slice(),
        b"4294967296\0synthetic time\0",
    ] {
        assert!(matches!(
            parse_server_hello(version),
            Err(WireError::InvalidField(_))
        ));
    }

    let capabilities = MIN_SERVER_VER_OPTIONAL_CAPABILITIES;
    for version in [capabilities - 1, capabilities, capabilities + 1] {
        let frame = start_api(CodecMode::for_server_version(version), version, 42, "caps").unwrap();
        let (payload, _) = read_frame(&frame).unwrap().unwrap();
        let envelope = decode_envelope(CodecMode::for_server_version(version), payload).unwrap();
        let mut fields = envelope.fields().unwrap();
        assert_eq!(fields.next_int().unwrap(), 2);
        assert_eq!(fields.next_int().unwrap(), 42);
        assert_eq!(
            fields.next_bytes(),
            (version >= capabilities).then_some(b"caps".as_slice())
        );
        assert_eq!(fields.next_bytes(), None);
    }

    let offset = PROTOBUF_MSG_ID_OFFSET;
    for id in [offset - 1, offset, offset + 1] {
        let bytes = id.to_be_bytes();
        for split in 0..4 {
            assert!(matches!(
                decode_envelope(CodecMode::RawIntId, &bytes[..split]),
                Err(WireError::Truncated(_))
            ));
        }
        let envelope = decode_envelope(CodecMode::RawIntId, &bytes).unwrap();
        assert_eq!(envelope.raw_msg_id, id);
        assert_eq!(envelope.msg_id, if id > offset { id - offset } else { id });
        assert_eq!(matches!(envelope.payload, Payload::Proto(_)), id > offset);
    }
    assert!(matches!(
        decode_envelope(CodecMode::AsciiId, b"9"),
        Err(WireError::Truncated(_))
    ));
    for bytes in [b"-1\0".as_slice(), b"4294967296\0", b"\0", b"\xff\0"] {
        assert!(matches!(
            decode_envelope(CodecMode::AsciiId, bytes),
            Err(WireError::InvalidField(_))
        ));
    }
}
