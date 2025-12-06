//! Student entity definition

use crate::ssdb_type::t_metadata;
use serde::{Deserialize, Serialize};

/// Student entity class
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Student {
    id: i32,
    group_belong: Vec<i32>,
    metadata: t_metadata,
}

impl Student {
    /// Create a new student with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a student with specified parameters
    pub fn with_params(id: i32, groups: Vec<i32>, metadata: t_metadata) -> Self {
        Self {
            id,
            group_belong: groups,
            metadata,
        }
    }

    // ID accessors

    /// Get the student ID
    pub fn get_id(&self) -> i32 {
        self.id
    }

    /// Set the student ID
    pub fn set_id(&mut self, id: i32) {
        self.id = id;
    }

    // Group accessors

    /// Get the groups this student belongs to
    pub fn get_groups(&self) -> &[i32] {
        &self.group_belong
    }

    /// Set the groups this student belongs to
    pub fn set_groups(&mut self, groups: Vec<i32>) {
        self.group_belong = groups;
    }

    /// Add this student to a group
    pub fn add_group(&mut self, group_id: i32) {
        self.group_belong.push(group_id);
    }

    /// Remove this student from a group
    /// Returns true if the student was in the group and was removed
    pub fn remove_group(&mut self, group_id: i32) -> bool {
        if let Some(pos) = self.group_belong.iter().position(|&id| id == group_id) {
            self.group_belong.remove(pos);
            true
        } else {
            false
        }
    }

    /// Check if this student belongs to a specific group
    pub fn belongs_to_group(&self, group_id: i32) -> bool {
        self.group_belong.contains(&group_id)
    }

    // Metadata accessors

    /// Get the metadata
    pub fn get_metadata(&self) -> &t_metadata {
        &self.metadata
    }

    /// Set the metadata
    pub fn set_metadata(&mut self, metadata: t_metadata) {
        self.metadata = metadata;
    }

    /// Set a metadata value
    pub fn set_metadata_value(&mut self, key: &str, value: &str) {
        self.metadata.insert(key.to_string(), value.to_string());
    }

    /// Get a metadata value
    pub fn get_metadata_value(&self, key: &str) -> String {
        self.metadata.get(key).cloned().unwrap_or_default()
    }
}

/// Trait for entities that support metadata operations
pub trait MetadataEntity {
    fn set_metadata_value(&mut self, key: &str, value: &str);
    fn get_metadata_value(&self, key: &str) -> String;
    fn get_metadata(&self) -> &t_metadata;
}

impl MetadataEntity for Student {
    fn set_metadata_value(&mut self, key: &str, value: &str) {
        Student::set_metadata_value(self, key, value);
    }

    fn get_metadata_value(&self, key: &str) -> String {
        Student::get_metadata_value(self, key)
    }

    fn get_metadata(&self) -> &t_metadata {
        Student::get_metadata(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_construction() {
        let s = Student::new();
        assert_eq!(s.get_id(), 0);
        assert!(s.get_groups().is_empty());
        assert!(s.get_metadata().is_empty());
    }

    #[test]
    fn test_parameterized_construction() {
        let groups = vec![1, 2, 3];
        let mut meta = t_metadata::new();
        meta.insert("name".to_string(), "Alice".to_string());
        meta.insert("age".to_string(), "20".to_string());

        let s = Student::with_params(100, groups, meta);

        assert_eq!(s.get_id(), 100);
        assert_eq!(s.get_groups().len(), 3);
        assert_eq!(s.get_metadata().len(), 2);
    }

    #[test]
    fn test_setters_and_getters() {
        let mut s = Student::new();
        s.set_id(42);
        assert_eq!(s.get_id(), 42);

        s.set_groups(vec![10, 20]);
        assert_eq!(s.get_groups().len(), 2);

        s.add_group(30);
        assert_eq!(s.get_groups().len(), 3);
    }

    #[test]
    fn test_metadata_operations() {
        let mut s = Student::new();
        s.set_metadata_value("name", "Bob");
        s.set_metadata_value("score", "95");

        assert_eq!(s.get_metadata_value("name"), "Bob");
        assert_eq!(s.get_metadata_value("score"), "95");
        assert_eq!(s.get_metadata_value("nonexistent"), "");
    }

    #[test]
    fn test_group_membership() {
        let mut s = Student::new();
        s.set_groups(vec![1, 2, 3]);

        assert!(s.belongs_to_group(1));
        assert!(s.belongs_to_group(2));
        assert!(s.belongs_to_group(3));
        assert!(!s.belongs_to_group(4));
    }

    #[test]
    fn test_remove_group() {
        let mut s = Student::new();
        s.set_groups(vec![1, 2, 3]);

        assert!(s.remove_group(2));
        assert!(!s.belongs_to_group(2));
        assert_eq!(s.get_groups().len(), 2);

        assert!(!s.remove_group(99)); // Non-existent group
    }
}
