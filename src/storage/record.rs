use crate::error::RecordDecodeErr;

pub fn encode_record(key: &str, value: &str) -> Vec<u8> {
    let key_bytes = key.as_bytes();
    let value_bytes = value.as_bytes();

    let key_len = key_bytes.len() as u32;
    let value_len = value_bytes.len() as u32;

    let key_len_bytes = key_len.to_le_bytes();
    let value_len_bytes = value_len.to_le_bytes();

    let mut record: Vec<u8> = vec![];

    record.extend_from_slice(&key_len_bytes);
    record.extend_from_slice(&value_len_bytes);
    record.extend_from_slice(key_bytes);
    record.extend_from_slice(value_bytes);

    record
}

pub fn decode_record(bytes: &[u8]) -> Result<(String, String), RecordDecodeErr> {
    if bytes.len() < 8 {
        return Err(RecordDecodeErr::HeaderTooShort);
    };
    let key_len = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let value_len = u32::from_le_bytes(bytes[4..8].try_into().unwrap());

    let expected_size = 8usize
        .checked_add(key_len as usize)
        .and_then(|size| size.checked_add(value_len as usize))
        .ok_or(RecordDecodeErr::LengthOverflow)?;

    if bytes.len() < expected_size {
        return Err(RecordDecodeErr::IncompleteRecord);
    };

    if bytes.len() > expected_size {
        return Err(RecordDecodeErr::TrailingBytes);
    };

    let key_start = 8;
    let key_end = key_start + key_len as usize;
    let value_end = expected_size;

    let key = String::from_utf8(bytes[key_start..key_end].to_vec())
        .map_err(|_| RecordDecodeErr::InvalidUtf8)?;
    let value = String::from_utf8(bytes[key_end..value_end].to_vec())
        .map_err(|_| RecordDecodeErr::InvalidUtf8)?;

    Ok((key, value))
}
