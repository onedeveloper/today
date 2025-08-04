use crate::types::Task;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum StorageError {
    IoError(io::Error),
    SerializationError(serde_json::Error),
    DirectoryCreationError(io::Error),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::IoError(err) => write!(f, "IO error: {}", err),
            StorageError::SerializationError(err) => write!(f, "Serialization error: {}", err),
            StorageError::DirectoryCreationError(err) => write!(f, "Directory creation error: {}", err),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StorageError::IoError(err) => Some(err),
            StorageError::SerializationError(err) => Some(err),
            StorageError::DirectoryCreationError(err) => Some(err),
        }
    }
}

impl From<io::Error> for StorageError {
    fn from(err: io::Error) -> Self {
        StorageError::IoError(err)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(err: serde_json::Error) -> Self {
        StorageError::SerializationError(err)
    }
}

pub struct TaskStorage {
    data_file: PathBuf,
}

impl TaskStorage {
    pub fn new() -> Result<Self, StorageError> {
        let home_dir = dirs::home_dir().ok_or_else(|| {
            StorageError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                "Could not find home directory",
            ))
        })?;

        let data_dir = home_dir.join(".local").join("data");
        if !data_dir.exists() {
            fs::create_dir_all(&data_dir)
                .map_err(StorageError::DirectoryCreationError)?;
        }

        let data_file = data_dir.join("today.json");
        
        Ok(TaskStorage { data_file })
    }

    pub fn load_tasks(&self) -> Result<HashMap<u64, Task>, StorageError> {
        if !self.data_file.exists() {
            return Ok(HashMap::new());
        }

        let content = fs::read_to_string(&self.data_file)?;
        if content.trim().is_empty() {
            return Ok(HashMap::new());
        }

        let tasks: HashMap<u64, Task> = serde_json::from_str(&content)?;
        Ok(tasks)
    }

    pub fn save_tasks(&self, tasks: &HashMap<u64, Task>) -> Result<(), StorageError> {
        let json_content = serde_json::to_string_pretty(tasks)?;
        
        // Atomic write: write to temp file first, then rename
        let temp_file = self.data_file.with_extension("tmp");
        
        {
            let mut file = fs::File::create(&temp_file)?;
            file.write_all(json_content.as_bytes())?;
            file.sync_all()?;
        }
        
        fs::rename(&temp_file, &self.data_file)?;
        Ok(())
    }

    pub fn get_data_file_path(&self) -> &Path {
        &self.data_file
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Task;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_load_tasks() {
        let temp_dir = TempDir::new().unwrap();
        let data_file = temp_dir.path().join("test_today.json");
        
        let storage = TaskStorage {
            data_file: data_file.clone(),
        };

        let mut tasks = HashMap::new();
        let task = Task::new(1, "Test task".to_string());
        tasks.insert(1, task);

        // Save tasks
        storage.save_tasks(&tasks).unwrap();

        // Load tasks
        let loaded_tasks = storage.load_tasks().unwrap();
        
        assert_eq!(loaded_tasks.len(), 1);
        assert_eq!(loaded_tasks.get(&1).unwrap().description, "Test task");
    }

    #[test]
    fn test_load_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let data_file = temp_dir.path().join("empty.json");
        
        let storage = TaskStorage {
            data_file: data_file.clone(),
        };

        let tasks = storage.load_tasks().unwrap();
        assert_eq!(tasks.len(), 0);
    }
}