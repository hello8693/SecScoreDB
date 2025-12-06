//! Database file operation helper class

use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Database file operation class
///
/// Provides binary file read/write operations using bincode for serialization
#[derive(Debug)]
pub struct DataBaseFile {
    file_path: PathBuf,
}

impl DataBaseFile {
    /// Create a new DataBaseFile with the specified path
    pub fn new<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let file_path = path.as_ref().to_path_buf();

        // Ensure the parent directory exists
        if let Some(parent) = file_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        // Create the file if it doesn't exist
        if !file_path.exists() {
            File::create(&file_path)?;
        }

        Ok(Self { file_path })
    }

    /// Get the file path
    pub fn get_path(&self) -> &Path {
        &self.file_path
    }

    /// Load all data from the file
    pub fn load_all<T>(&self) -> std::io::Result<HashMap<i32, T>>
    where
        T: DeserializeOwned,
    {
        // Check if file is empty
        let metadata = fs::metadata(&self.file_path)?;
        if metadata.len() == 0 {
            return Ok(HashMap::new());
        }

        let file = File::open(&self.file_path)?;
        let mut reader = BufReader::new(file);
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)?;

        if buffer.is_empty() {
            return Ok(HashMap::new());
        }

        match bincode::deserialize(&buffer) {
            Ok(data) => Ok(data),
            Err(e) => {
                eprintln!("[DB Load Error] {}: {}", self.file_path.display(), e);
                Ok(HashMap::new())
            }
        }
    }

    /// Save all data to the file
    pub fn save_all<T>(&self, data_map: &HashMap<i32, T>) -> std::io::Result<()>
    where
        T: Serialize,
    {
        let file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(&self.file_path)?;

        let mut writer = BufWriter::new(file);

        match bincode::serialize(data_map) {
            Ok(encoded) => {
                writer.write_all(&encoded)?;
                writer.flush()?;
                Ok(())
            }
            Err(e) => {
                eprintln!("[DB Save Error] {}: {}", self.file_path.display(), e);
                Err(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Serialization error: {}", e),
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use tempfile::tempdir;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestEntity {
        id: i32,
        name: String,
    }

    #[test]
    fn test_create_database_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.bin");

        let db_file = DataBaseFile::new(&path).unwrap();
        assert!(db_file.get_path().exists());
    }

    #[test]
    fn test_load_empty_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("empty.bin");

        let db_file = DataBaseFile::new(&path).unwrap();
        let data: HashMap<i32, TestEntity> = db_file.load_all().unwrap();

        assert!(data.is_empty());
    }

    #[test]
    fn test_save_and_load() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("data.bin");

        let db_file = DataBaseFile::new(&path).unwrap();

        let mut data: HashMap<i32, TestEntity> = HashMap::new();
        data.insert(
            1,
            TestEntity {
                id: 1,
                name: "Alice".to_string(),
            },
        );
        data.insert(
            2,
            TestEntity {
                id: 2,
                name: "Bob".to_string(),
            },
        );

        db_file.save_all(&data).unwrap();

        let loaded: HashMap<i32, TestEntity> = db_file.load_all().unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded.get(&1).unwrap().name, "Alice");
        assert_eq!(loaded.get(&2).unwrap().name, "Bob");
    }

    #[test]
    fn test_overwrite_data() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("overwrite.bin");

        let db_file = DataBaseFile::new(&path).unwrap();

        let mut data1: HashMap<i32, TestEntity> = HashMap::new();
        data1.insert(
            1,
            TestEntity {
                id: 1,
                name: "First".to_string(),
            },
        );
        db_file.save_all(&data1).unwrap();

        let mut data2: HashMap<i32, TestEntity> = HashMap::new();
        data2.insert(
            2,
            TestEntity {
                id: 2,
                name: "Second".to_string(),
            },
        );
        db_file.save_all(&data2).unwrap();

        let loaded: HashMap<i32, TestEntity> = db_file.load_all().unwrap();

        assert_eq!(loaded.len(), 1);
        assert!(loaded.get(&1).is_none());
        assert_eq!(loaded.get(&2).unwrap().name, "Second");
    }

    #[test]
    fn test_create_with_parent_directories() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested/deeply/test.bin");

        let db_file = DataBaseFile::new(&path).unwrap();
        assert!(db_file.get_path().exists());
    }
}
