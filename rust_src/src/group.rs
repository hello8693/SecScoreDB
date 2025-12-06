//! Group entity definition

use crate::ssdb_type::t_metadata;
use crate::student::MetadataEntity;
use serde::{Deserialize, Serialize};

/// Group entity class
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Group {
    id: i32,
    contain_students: Vec<i32>,
    metadata: t_metadata,
}

impl Group {
    /// Create a new group with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a group with specified parameters
    pub fn with_params(id: i32, students: Vec<i32>, metadata: t_metadata) -> Self {
        Self {
            id,
            contain_students: students,
            metadata,
        }
    }

    // ID accessors

    /// Get the group ID
    pub fn get_id(&self) -> i32 {
        self.id
    }

    /// Set the group ID
    pub fn set_id(&mut self, id: i32) {
        self.id = id;
    }

    // Student accessors

    /// Get the students in this group
    pub fn get_students(&self) -> &[i32] {
        &self.contain_students
    }

    /// Set the students in this group
    pub fn set_students(&mut self, students: Vec<i32>) {
        self.contain_students = students;
    }

    /// Add a student to this group
    pub fn add_student(&mut self, student_id: i32) {
        self.contain_students.push(student_id);
    }

    /// Remove a student from this group
    /// Returns true if the student was in the group and was removed
    pub fn remove_student(&mut self, student_id: i32) -> bool {
        if let Some(pos) = self.contain_students.iter().position(|&id| id == student_id) {
            self.contain_students.remove(pos);
            true
        } else {
            false
        }
    }

    /// Check if this group contains a specific student
    pub fn contains_student(&self, student_id: i32) -> bool {
        self.contain_students.contains(&student_id)
    }

    /// Get the number of students in this group
    pub fn student_count(&self) -> usize {
        self.contain_students.len()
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

impl MetadataEntity for Group {
    fn set_metadata_value(&mut self, key: &str, value: &str) {
        Group::set_metadata_value(self, key, value);
    }

    fn get_metadata_value(&self, key: &str) -> String {
        Group::get_metadata_value(self, key)
    }

    fn get_metadata(&self) -> &t_metadata {
        Group::get_metadata(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_construction() {
        let g = Group::new();
        assert_eq!(g.get_id(), 0);
        assert!(g.get_students().is_empty());
        assert!(g.get_metadata().is_empty());
    }

    #[test]
    fn test_parameterized_construction() {
        let students = vec![101, 102, 103];
        let mut meta = t_metadata::new();
        meta.insert("title".to_string(), "Class A".to_string());

        let g = Group::with_params(1, students, meta);

        assert_eq!(g.get_id(), 1);
        assert_eq!(g.get_students().len(), 3);
        assert_eq!(g.get_metadata_value("title"), "Class A");
    }

    #[test]
    fn test_student_operations() {
        let mut g = Group::new();
        g.add_student(101);
        g.add_student(102);

        assert_eq!(g.student_count(), 2);
        assert!(g.contains_student(101));
        assert!(g.contains_student(102));
        assert!(!g.contains_student(103));
    }

    #[test]
    fn test_remove_student() {
        let mut g = Group::new();
        g.set_students(vec![101, 102, 103]);

        assert!(g.remove_student(102));
        assert!(!g.contains_student(102));
        assert_eq!(g.student_count(), 2);

        assert!(!g.remove_student(999)); // Non-existent student
    }

    #[test]
    fn test_metadata_operations() {
        let mut g = Group::new();
        g.set_metadata_value("title", "Math Class");
        g.set_metadata_value("level", "3");

        assert_eq!(g.get_metadata_value("title"), "Math Class");
        assert_eq!(g.get_metadata_value("level"), "3");
    }
}
