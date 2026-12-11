use crate::{
    error::{RecordDecodeErr, StoraDbError},
    storage::record::{decode_record, encode_record},
};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
};

pub struct StorageFile {
    file: File,
}

impl StorageFile {
    pub fn open(path: &str) -> Result<Self, StoraDbError> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(path)?;
        Ok(Self { file })
    }

    pub fn append_record(&mut self, key: &str, value: &str) -> Result<(), StoraDbError> {
        let encoded = encode_record(key, value);
        self.file.write_all(&encoded)?;
        self.file.sync_all()?;

        Ok(())
    }

    pub fn read_all(&mut self) -> Result<Vec<(String, String)>, StoraDbError> {
        self.file.seek(SeekFrom::Start(0))?;

        let mut data = Vec::new();
        self.file.read_to_end(&mut data)?;

        let mut pos = 0;
        let mut records = Vec::new();

        while pos < data.len() {
            if data.len() - pos < 8 {
                break;
            };

            let key_len = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap());
            let value_len = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().unwrap());
            let record_size = 8usize
                .checked_add(key_len as usize)
                .and_then(|size| size.checked_add(value_len as usize))
                .ok_or(RecordDecodeErr::LengthOverflow)?;

            if data.len() - pos < record_size {
                break;
            };

            let record_bytes = &data[pos..pos + record_size];
            let record = decode_record(record_bytes)?;
            records.push(record);

            pos += record_size;
        }

        Ok(records)
    }
}
