#[cfg(test)]
mod tests {
    use stora_db::error::RecordDecodeErr;
    use stora_db::storage::record::{decode_record, encode_record};

    #[test]
    fn test_encode_record() {
        let record = encode_record("name", "Vijay");

        assert_eq!(record.len(), 17);
        assert_eq!(&record[0..4], &[4, 0, 0, 0]);
        assert_eq!(&record[4..8], &[5, 0, 0, 0]);
        assert_eq!(&record[8..12], b"name");
        assert_eq!(&record[12..17], b"Vijay");
    }

    #[test]
    fn test_decode_incomplete_record() {
        let mut encoded = encode_record("name", "Vijay");
        encoded.pop();

        assert_eq!(
            decode_record(&encoded),
            Err(RecordDecodeErr::IncompleteRecord)
        );
    }

    #[test]
    fn test_decode_trailing_bytes() {
        let mut encoded = encode_record("name", "Vijay");
        encoded.push(99);

        assert_eq!(decode_record(&encoded), Err(RecordDecodeErr::TrailingBytes));
    }

    #[test]
    fn test_decode_record() {
        let encoded = encode_record("name", "Vijay");
        let decoded = decode_record(&encoded);

        assert_eq!(decoded, Ok(("name".to_string(), "Vijay".to_string())));
    }
}
