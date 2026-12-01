//! Legacy payload codec: NUL-terminated ASCII fields.

use crate::error::WireError;

/// Append one field (`value` + NUL terminator) to a payload buffer.
///
/// Values must not contain NUL. Empty fields are legal and common.
pub fn push_field(buf: &mut Vec<u8>, value: &str) -> Result<(), WireError> {
    if value.as_bytes().contains(&0) {
        return Err(WireError::InvalidField("field contains NUL".into()));
    }
    buf.extend_from_slice(value.as_bytes());
    buf.push(0);
    Ok(())
}

/// Convenience for integer fields.
pub fn push_int_field(buf: &mut Vec<u8>, value: i64) -> Result<(), WireError> {
    push_field(buf, &value.to_string())
}

/// Zero-copy reader over a NUL-delimited payload.
pub struct FieldReader<'a> {
    rest: &'a [u8],
    index: usize,
}

impl<'a> FieldReader<'a> {
    pub fn new(payload: &'a [u8]) -> Self {
        Self { rest: payload, index: 0 }
    }

    /// Next field as raw bytes (without the NUL), or None when exhausted.
    pub fn next_bytes(&mut self) -> Option<&'a [u8]> {
        if self.rest.is_empty() {
            return None;
        }
        self.index += 1;
        match self.rest.iter().position(|&b| b == 0) {
            Some(pos) => {
                let field = &self.rest[..pos];
                self.rest = &self.rest[pos + 1..];
                Some(field)
            }
            None => {
                // Trailing unterminated bytes: surface them as a final field.
                let field = self.rest;
                self.rest = &[];
                Some(field)
            }
        }
    }

    /// Next field as UTF-8 (IB payloads are ASCII-printable by contract).
    pub fn next_str(&mut self) -> Result<&'a str, WireError> {
        let idx = self.index;
        let bytes = self
            .next_bytes()
            .ok_or(WireError::MissingField(idx))?;
        std::str::from_utf8(bytes)
            .map_err(|_| WireError::InvalidField(format!("field {idx} is not valid UTF-8")))
    }

    /// Next field parsed as an integer.
    pub fn next_int(&mut self) -> Result<i64, WireError> {
        let idx = self.index;
        let s = self.next_str()?;
        s.parse()
            .map_err(|_| WireError::InvalidField(format!("field {idx} is not an int: {s:?}")))
    }

    /// Remaining fields as strings (lossy), for diagnostics/dump output.
    pub fn remaining_lossy(mut self) -> Vec<String> {
        let mut out = Vec::new();
        while let Some(b) = self.next_bytes() {
            out.push(String::from_utf8_lossy(b).into_owned());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_read_fields() {
        let mut buf = Vec::new();
        push_int_field(&mut buf, 71).unwrap();
        push_field(&mut buf, "").unwrap();
        push_field(&mut buf, "DU1234567").unwrap();
        assert_eq!(buf, b"71\0\0DU1234567\0");

        let mut r = FieldReader::new(&buf);
        assert_eq!(r.next_int().unwrap(), 71);
        assert_eq!(r.next_str().unwrap(), "");
        assert_eq!(r.next_str().unwrap(), "DU1234567");
        assert!(r.next_bytes().is_none());
    }

    #[test]
    fn nul_in_field_rejected() {
        let mut buf = Vec::new();
        assert!(push_field(&mut buf, "a\0b").is_err());
    }
}
