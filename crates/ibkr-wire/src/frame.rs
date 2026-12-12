//! Length-prefixed framing (sans-IO).
//!
//! Every message after the initial `API\0` magic travels as:
//! `[u32 big-endian payload length][payload bytes]`.

use crate::consts::MAX_MSG_LEN;
use crate::error::WireError;

/// Append one frame (length prefix + payload) to `buf`.
pub fn write_frame(buf: &mut Vec<u8>, payload: &[u8]) -> Result<(), WireError> {
    write_frame_parts(buf, &[payload])
}

pub(crate) fn write_frame_parts(buf: &mut Vec<u8>, parts: &[&[u8]]) -> Result<(), WireError> {
    let len = parts.iter().fold(0usize, |len, part| len.saturating_add(part.len()));
    if len > MAX_MSG_LEN {
        return Err(WireError::FrameTooLarge(len));
    }
    buf.reserve(4 + len);
    buf.extend_from_slice(&(len as u32).to_be_bytes());
    for part in parts {
        buf.extend_from_slice(part);
    }
    Ok(())
}

/// Try to decode one frame from the front of `buf`.
///
/// Returns `Ok(Some((payload, consumed)))` when a complete frame is present,
/// `Ok(None)` when more bytes are needed. `consumed` includes the 4-byte prefix,
/// so the caller advances its buffer by `consumed`.
pub fn read_frame(buf: &[u8]) -> Result<Option<(&[u8], usize)>, WireError> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len > MAX_MSG_LEN {
        return Err(WireError::FrameTooLarge(len));
    }
    if buf.len() < 4 + len {
        return Ok(None);
    }
    Ok(Some((&buf[4..4 + len], 4 + len)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"hello\0world\0").unwrap();
        let (payload, consumed) = read_frame(&buf).unwrap().unwrap();
        assert_eq!(payload, b"hello\0world\0");
        assert_eq!(consumed, buf.len());
    }

    #[test]
    fn partial_frame_needs_more() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"abcdef").unwrap();
        assert!(read_frame(&buf[..3]).unwrap().is_none()); // prefix incomplete
        assert!(read_frame(&buf[..7]).unwrap().is_none()); // payload incomplete
    }

    #[test]
    fn two_frames_in_one_buffer() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"one").unwrap();
        write_frame(&mut buf, b"two").unwrap();
        let (p1, c1) = read_frame(&buf).unwrap().unwrap();
        assert_eq!(p1, b"one");
        let (p2, c2) = read_frame(&buf[c1..]).unwrap().unwrap();
        assert_eq!(p2, b"two");
        assert_eq!(c1 + c2, buf.len());
    }

    #[test]
    fn oversize_rejected() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&(MAX_MSG_LEN as u32 + 1).to_be_bytes());
        assert!(matches!(read_frame(&buf), Err(WireError::FrameTooLarge(_))));
    }
}
