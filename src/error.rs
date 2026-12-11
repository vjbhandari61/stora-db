use std::io;

#[derive(Debug)]
pub enum StoraDbError {
    Io(io::Error),
    RecordDecode(RecordDecodeErr),
}

#[derive(Debug, PartialEq)]
pub enum RecordDecodeErr {
    HeaderTooShort,
    IncompleteRecord,
    InvalidUtf8,
    TrailingBytes,
    LengthOverflow,
}

impl From<io::Error> for StoraDbError {
    fn from(error: io::Error) -> Self {
        StoraDbError::Io(error)
    }
}

impl From<RecordDecodeErr> for StoraDbError {
    fn from(error: RecordDecodeErr) -> Self {
        StoraDbError::RecordDecode(error)
    }
}
