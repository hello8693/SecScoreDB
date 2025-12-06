//! Core type definitions for SecScoreDB

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

/// Metadata type (key-value storage)
/// Uses BTreeMap for ordered keys like C++ std::map with std::less<>
pub type t_metadata = BTreeMap<String, String>;

/// Event type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EventType {
    Group = 0,
    Student = 1,
}

impl EventType {
    /// Convert EventType to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            EventType::Group => "Group",
            EventType::Student => "Student",
        }
    }
}

impl TryFrom<i32> for EventType {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(EventType::Group),
            1 => Ok(EventType::Student),
            _ => Err(()),
        }
    }
}

/// Database file type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DataBaseFileType {
    Event = 0,
    Student = 1,
    Group = 2,
}
