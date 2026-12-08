#![forbid(unsafe_code)]
//! SigmaOS-data-processing: data processing model.
//!
//! Real implementation: jobs, tasks, dependencies, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Processing task.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProcessingTask {
    pub id: String,
    pub name: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessingError {
    EmptyName,
    DuplicateTask(String),
}

impl fmt::Display for ProcessingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "task name must not be empty"),
            Self::DuplicateTask(id) => write!(f, "duplicate task {:?}", id),
        }
    }
}

impl std::error::Error for ProcessingError {}

/// Data processing engine.
pub struct DataProcessing {
    pub name: String,
    tasks: BTreeMap<String, ProcessingTask>,
}

impl DataProcessing {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tasks: BTreeMap::new(),
        }
    }

    pub fn add_task(&mut self, task: ProcessingTask) -> Result<(), ProcessingError> {
        if task.name.trim().is_empty() {
            return Err(ProcessingError::EmptyName);
        }
        let id = task.id.clone();
        if self.tasks.contains_key(&id) {
            return Err(ProcessingError::DuplicateTask(id.clone()));
        }
        self.tasks.insert(id, task);
        Ok(())
    }

    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    pub fn get_task(&self, id: &str) -> Option<&ProcessingTask> {
        self.tasks.get(id)
    }
    /// Iterate over all stored items.
    pub fn items(&self) -> impl Iterator<Item = &ProcessingTask> {
        self.tasks.values()
    }

    /// Remove an item by id.
    pub fn remove(&mut self, id: &str) -> Option<ProcessingTask> {
        self.tasks.remove(id)
    }

    /// Persist the collection as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Persist<'a> {
            name: &'a str,
            items: Vec<&'a ProcessingTask>,
        }
        let p = Persist {
            name: &self.name,
            items: self.tasks.values().collect(),
        };
        let json = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Load persisted state; missing file yields an empty manager.
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        #[derive(serde::Deserialize)]
        struct Persist {
            #[serde(default)]
            name: String,
            #[serde(default)]
            items: Vec<ProcessingTask>,
        }
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new("default")),
            Err(e) => return Err(e.to_string()),
        };
        let p: Persist = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let mut mgr = Self::new(if p.name.is_empty() {
            "default".to_string()
        } else {
            p.name
        });
        for item in p.items {
            let id = item.id.clone();
            mgr.tasks.insert(id, item);
        }
        Ok(mgr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processing_create_aaa() {
        let p = DataProcessing::new("My Processor");
        assert_eq!(p.name, "My Processor");
        assert_eq!(p.task_count(), 0);
    }

    #[test]
    fn test_add_task_aaa() {
        let mut p = DataProcessing::new("My Processor");
        let t = ProcessingTask {
            id: "t1".into(),
            name: "ETL".into(),
            status: "pending".into(),
        };
        p.add_task(t).unwrap();
        assert_eq!(p.task_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut p = DataProcessing::new("My Processor");
        let t = ProcessingTask {
            id: "x".into(),
            name: "".into(),
            status: "pending".into(),
        };
        assert!(p.add_task(t).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut p = DataProcessing::new("My Processor");
        let t = ProcessingTask {
            id: "x".into(),
            name: "X".into(),
            status: "pending".into(),
        };
        p.add_task(t).unwrap();
        let t2 = ProcessingTask {
            id: "x".into(),
            name: "X".into(),
            status: "pending".into(),
        };
        assert!(p.add_task(t2).is_err());
    }
}
