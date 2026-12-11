#[cfg(test)]
mod tests {
    use std::{
        fs::{self, OpenOptions},
        io::Write,
    };
    use stora_db::storage::file::StorageFile;

    #[test]
    fn test_data_persistence_across_restarts() {
        let mut storage = StorageFile::open("data_persistence_test.db").unwrap();

        storage.append_record("name", "Vijay").unwrap();
        storage.append_record("language", "Rust").unwrap();

        drop(storage);

        let mut file = StorageFile::open("data_persistence_test.db").unwrap();

        let records = file.read_all().unwrap();

        assert_eq!(
            records,
            vec![
                ("name".to_string(), "Vijay".to_string()),
                ("language".to_string(), "Rust".to_string()),
            ]
        );

        drop(file);
        let _ = std::fs::remove_file("data_persistence_test.db");
    }

    #[test]
    fn test_append_and_read_multiple_records() {
        let mut storage = StorageFile::open("append_and_read_test.db").unwrap();

        storage.append_record("name", "Vijay").unwrap();
        storage.append_record("language", "Rust").unwrap();
        storage.append_record("city", "Dehradun").unwrap();

        let records = storage.read_all().unwrap();

        assert_eq!(
            records,
            vec![
                ("name".to_string(), "Vijay".to_string()),
                ("language".to_string(), "Rust".to_string()),
                ("city".to_string(), "Dehradun".to_string())
            ]
        );

        drop(storage);
        let _ = std::fs::remove_file("append_and_read_test.db");
    }

    #[test]
    fn test_recover_incomplete_final_record() {
        let mut storage = StorageFile::open("recovery_test.db").unwrap();

        storage.append_record("name", "Vijay").unwrap();
        storage.append_record("language", "Rust").unwrap();

        drop(storage);

        let mut file = OpenOptions::new()
            .append(true)
            .open("recovery_test.db")
            .unwrap();

        file.write_all(&[4, 0, 0, 0]).unwrap();

        drop(file);

        let mut storage = StorageFile::open("recovery_test.db").unwrap();

        let records = storage.read_all().unwrap();

        assert_eq!(
            records,
            vec![
                ("name".to_string(), "Vijay".to_string()),
                ("language".to_string(), "Rust".to_string())
            ]
        );

        drop(storage);
        let _ = fs::remove_file("recovery_test.db");
    }

    #[test]
    fn test_recover_incomplete_final_payload() {
        let mut storage = StorageFile::open("recovery_payload_test.db").unwrap();

        storage.append_record("name", "Vijay").unwrap();
        storage.append_record("language", "Rust").unwrap();

        drop(storage);

        let mut file = OpenOptions::new()
            .append(true)
            .open("recovery_payload_test.db")
            .unwrap();

        file.write_all(&[4, 0, 0, 0, 5, 0, 0, 0, b'c', b'i', b't'])
            .unwrap();

        drop(file);

        let mut storage = StorageFile::open("recovery_payload_test.db").unwrap();
        let records = storage.read_all().unwrap();

        assert_eq!(
            records,
            vec![
                ("name".to_string(), "Vijay".to_string()),
                ("language".to_string(), "Rust".to_string()),
            ]
        );

        drop(storage);
        let _ = fs::remove_file("recovery_payload_test.db");
    }
}
