//! Event entity definition

use crate::ssdb_type::EventType;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Invalid ID constant
pub const INVALID_ID: i32 = -1;

/// Event entity class
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    event_time: DateTime<Utc>,
    id: i32,
    event_type: EventType,
    operating_object: i32,
    reason: String,
    operate_person: i32,
    delta_score: i32,
    erased: bool,
}

impl Default for Event {
    fn default() -> Self {
        Self {
            event_time: Utc::now(),
            id: INVALID_ID,
            event_type: EventType::Student,
            operating_object: 0,
            reason: String::new(),
            operate_person: 0,
            delta_score: 0,
            erased: false,
        }
    }
}

impl Event {
    /// Create a new event with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an event with specified parameters
    pub fn with_params(
        id: i32,
        event_type: EventType,
        operating_object: i32,
        reason: String,
        operate_person: i32,
        delta_score: i32,
    ) -> Self {
        Self {
            event_time: Utc::now(),
            id,
            event_type,
            operating_object,
            reason,
            operate_person,
            delta_score,
            erased: false,
        }
    }

    /// Create an event with specified parameters and time
    pub fn with_params_and_time(
        id: i32,
        event_type: EventType,
        operating_object: i32,
        reason: String,
        operate_person: i32,
        delta_score: i32,
        time: DateTime<Utc>,
    ) -> Self {
        Self {
            event_time: time,
            id,
            event_type,
            operating_object,
            reason,
            operate_person,
            delta_score,
            erased: false,
        }
    }

    // Getters

    /// Get the event time
    pub fn get_event_time(&self) -> DateTime<Utc> {
        self.event_time
    }

    /// Get the event ID
    pub fn get_id(&self) -> i32 {
        self.id
    }

    /// Get the event type
    pub fn get_event_type(&self) -> EventType {
        self.event_type
    }

    /// Get the operating object ID
    pub fn get_operating_object(&self) -> i32 {
        self.operating_object
    }

    /// Get the reason
    pub fn get_reason(&self) -> &str {
        &self.reason
    }

    /// Get the operate person ID
    pub fn get_operate_person(&self) -> i32 {
        self.operate_person
    }

    /// Get the delta score
    pub fn get_delta_score(&self) -> i32 {
        self.delta_score
    }

    /// Check if the event is erased
    pub fn is_erased(&self) -> bool {
        self.erased
    }

    // Setters

    /// Set the event time
    pub fn set_event_time(&mut self, time: DateTime<Utc>) {
        self.event_time = time;
    }

    /// Set the event ID
    pub fn set_id(&mut self, id: i32) {
        self.id = id;
    }

    /// Set the event type
    pub fn set_event_type(&mut self, event_type: EventType) {
        self.event_type = event_type;
    }

    /// Set the operating object ID
    pub fn set_operating_object(&mut self, obj: i32) {
        self.operating_object = obj;
    }

    /// Set the reason
    pub fn set_reason(&mut self, reason: String) {
        self.reason = reason;
    }

    /// Set the operate person ID
    pub fn set_operate_person(&mut self, person: i32) {
        self.operate_person = person;
    }

    /// Set the delta score
    pub fn set_delta_score(&mut self, score: i32) {
        self.delta_score = score;
    }

    /// Set the erased flag
    pub fn set_erased(&mut self, erased: bool) {
        self.erased = erased;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_construction() {
        let e = Event::new();
        assert_eq!(e.get_id(), INVALID_ID);
        assert_eq!(e.get_event_type(), EventType::Student);
        assert_eq!(e.get_operating_object(), 0);
        assert!(e.get_reason().is_empty());
        assert_eq!(e.get_operate_person(), 0);
        assert_eq!(e.get_delta_score(), 0);
        assert!(!e.is_erased());
    }

    #[test]
    fn test_parameterized_construction() {
        let e = Event::with_params(1, EventType::Group, 100, "Test reason".to_string(), 42, 10);

        assert_eq!(e.get_id(), 1);
        assert_eq!(e.get_event_type(), EventType::Group);
        assert_eq!(e.get_operating_object(), 100);
        assert_eq!(e.get_reason(), "Test reason");
        assert_eq!(e.get_operate_person(), 42);
        assert_eq!(e.get_delta_score(), 10);
        assert!(!e.is_erased());
    }

    #[test]
    fn test_setters_and_getters() {
        let mut e = Event::new();

        e.set_id(99);
        assert_eq!(e.get_id(), 99);

        e.set_event_type(EventType::Group);
        assert_eq!(e.get_event_type(), EventType::Group);

        e.set_operating_object(200);
        assert_eq!(e.get_operating_object(), 200);

        e.set_reason("Updated reason".to_string());
        assert_eq!(e.get_reason(), "Updated reason");

        e.set_operate_person(50);
        assert_eq!(e.get_operate_person(), 50);

        e.set_delta_score(-5);
        assert_eq!(e.get_delta_score(), -5);

        e.set_erased(true);
        assert!(e.is_erased());
    }

    #[test]
    fn test_time_operations() {
        let mut e = Event::new();
        let now = Utc::now();

        e.set_event_time(now);
        assert_eq!(e.get_event_time(), now);
    }

    #[test]
    fn test_invalid_id_constant() {
        assert_eq!(INVALID_ID, -1);
    }
}
