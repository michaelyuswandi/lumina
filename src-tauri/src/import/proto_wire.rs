//! Minimal, spec-compliant Google Protocol Buffers binary wire-format decoder.
//! Used by `propresenter7.rs` to decode `rv.data.Presentation` without needing `protoc` or external crates.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireValue<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtoField<'a> {
    pub number: u32,
    pub value: WireValue<'a>,
}

/// Decode all top-level fields from a protobuf message slice.
pub fn decode_fields<'a>(data: &'a [u8]) -> Result<Vec<ProtoField<'a>>, String> {
    let mut fields = Vec::new();
    let mut pos = 0usize;

    while pos < data.len() {
        let tag = read_varint(data, &mut pos)?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        if field_number == 0 {
            return Err("Invalid protobuf field number 0".into());
        }

        match wire_type {
            0 => {
                let v = read_varint(data, &mut pos)?;
                fields.push(ProtoField {
                    number: field_number,
                    value: WireValue::Varint(v),
                });
            }
            1 => {
                if pos + 8 > data.len() {
                    return Err("Truncated protobuf fixed64 field".into());
                }
                let v = u64::from_le_bytes(data[pos..pos + 8].try_into().unwrap());
                pos += 8;
                fields.push(ProtoField {
                    number: field_number,
                    value: WireValue::Fixed64(v),
                });
            }
            2 => {
                let len = read_varint(data, &mut pos)? as usize;
                if pos + len > data.len() {
                    return Err("Truncated protobuf length-delimited field".into());
                }
                let slice = &data[pos..pos + len];
                pos += len;
                fields.push(ProtoField {
                    number: field_number,
                    value: WireValue::Bytes(slice),
                });
            }
            3 => {
                // Deprecated start-group: skip until matching end-group (wire_type == 4)
                skip_group(data, &mut pos, field_number)?;
            }
            4 => {
                return Err("Unexpected protobuf end-group tag".into());
            }
            5 => {
                if pos + 4 > data.len() {
                    return Err("Truncated protobuf fixed32 field".into());
                }
                let v = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
                pos += 4;
                fields.push(ProtoField {
                    number: field_number,
                    value: WireValue::Fixed32(v),
                });
            }
            other => {
                return Err(format!("Unknown protobuf wire type {other}"));
            }
        }
    }

    Ok(fields)
}

pub fn read_varint(data: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;
    loop {
        if *pos >= data.len() {
            return Err("Truncated protobuf varint".into());
        }
        let byte = data[*pos];
        *pos += 1;
        result |= ((byte & 0x7F) as u64) << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift >= 64 {
            return Err("Protobuf varint overflow".into());
        }
    }
}

fn skip_group(data: &[u8], pos: &mut usize, group_field: u32) -> Result<(), String> {
    while *pos < data.len() {
        let tag = read_varint(data, pos)?;
        let fnum = (tag >> 3) as u32;
        let wtype = (tag & 0x07) as u8;
        match wtype {
            0 => { read_varint(data, pos)?; }
            1 => {
                if *pos + 8 > data.len() { return Err("Truncated group fixed64".into()); }
                *pos += 8;
            }
            2 => {
                let len = read_varint(data, pos)? as usize;
                if *pos + len > data.len() { return Err("Truncated group bytes".into()); }
                *pos += len;
            }
            3 => skip_group(data, pos, fnum)?,
            4 => {
                if fnum == group_field {
                    return Ok(());
                }
                return Err("Mismatched protobuf end-group".into());
            }
            5 => {
                if *pos + 4 > data.len() { return Err("Truncated group fixed32".into()); }
                *pos += 4;
            }
            _ => return Err(format!("Unknown wire type {wtype} in group")),
        }
    }
    Err("Unterminated protobuf group".into())
}

pub fn first_string<'a>(fields: &'a [ProtoField<'a>], number: u32) -> Option<String> {
    fields.iter().find_map(|f| {
        if f.number == number {
            if let WireValue::Bytes(b) = f.value {
                return Some(String::from_utf8_lossy(b).into_owned());
            }
        }
        None
    })
}

pub fn first_bytes<'a>(fields: &'a [ProtoField<'a>], number: u32) -> Option<&'a [u8]> {
    fields.iter().find_map(|f| {
        if f.number == number {
            if let WireValue::Bytes(b) = f.value {
                return Some(b);
            }
        }
        None
    })
}

pub fn all_bytes<'a>(fields: &'a [ProtoField<'a>], number: u32) -> Vec<&'a [u8]> {
    fields
        .iter()
        .filter_map(|f| {
            if f.number == number {
                if let WireValue::Bytes(b) = f.value {
                    return Some(b);
                }
            }
            None
        })
        .collect()
}

pub fn first_bool(fields: &[ProtoField<'_>], number: u32) -> Option<bool> {
    fields.iter().find_map(|f| {
        if f.number == number {
            if let WireValue::Varint(v) = f.value {
                return Some(v != 0);
            }
        }
        None
    })
}

#[cfg(test)]
pub fn encode_varint(mut v: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if v == 0 {
            break;
        }
    }
}

#[cfg(test)]
pub fn encode_bytes_field(field_number: u32, payload: &[u8], out: &mut Vec<u8>) {
    encode_varint(((field_number as u64) << 3) | 2, out);
    encode_varint(payload.len() as u64, out);
    out.extend_from_slice(payload);
}

#[cfg(test)]
pub fn encode_varint_field(field_number: u32, val: u64, out: &mut Vec<u8>) {
    encode_varint((field_number as u64) << 3, out);
    encode_varint(val, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_varint_and_bytes_fields() {
        let mut buf = Vec::new();
        encode_bytes_field(2, b"Amazing Grace", &mut buf);
        encode_varint_field(4, 1, &mut buf);
        let fields = decode_fields(&buf).unwrap();
        assert_eq!(first_string(&fields, 2).as_deref(), Some("Amazing Grace"));
        assert_eq!(first_bool(&fields, 4), Some(true));
    }
}
