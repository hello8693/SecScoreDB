//! Schema definition and field types

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Field type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FieldType {
    Int = 0,
    Double = 1,
    String = 2,
    Unknown = 255,
}

impl FieldType {
    /// Convert FieldType to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            FieldType::Int => "Int",
            FieldType::Double => "Double",
            FieldType::String => "String",
            FieldType::Unknown => "Unknown",
        }
    }
}

impl std::fmt::Display for FieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Schema definition type
pub type SchemaDef = HashMap<String, FieldType>;

/// Trait for types that support dynamic field values
pub trait SupportedValue {}

impl SupportedValue for i32 {}
impl SupportedValue for i64 {}
impl SupportedValue for f64 {}
impl SupportedValue for String {}
impl SupportedValue for &str {}

/// Get the FieldType for a given Rust type
pub fn get_type_id<T>() -> FieldType
where
    T: 'static,
{
    use std::any::TypeId;

    let type_id = TypeId::of::<T>();

    if type_id == TypeId::of::<String>() || type_id == TypeId::of::<&str>() {
        FieldType::String
    } else if type_id == TypeId::of::<f64>() || type_id == TypeId::of::<f32>() {
        FieldType::Double
    } else if type_id == TypeId::of::<i32>()
        || type_id == TypeId::of::<i64>()
        || type_id == TypeId::of::<i16>()
        || type_id == TypeId::of::<i8>()
        || type_id == TypeId::of::<u32>()
        || type_id == TypeId::of::<u64>()
        || type_id == TypeId::of::<u16>()
        || type_id == TypeId::of::<u8>()
    {
        FieldType::Int
    } else {
        FieldType::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_type_id_int() {
        assert_eq!(get_type_id::<i32>(), FieldType::Int);
        assert_eq!(get_type_id::<i64>(), FieldType::Int);
        assert_eq!(get_type_id::<u32>(), FieldType::Int);
    }

    #[test]
    fn test_get_type_id_double() {
        assert_eq!(get_type_id::<f64>(), FieldType::Double);
        assert_eq!(get_type_id::<f32>(), FieldType::Double);
    }

    #[test]
    fn test_get_type_id_string() {
        assert_eq!(get_type_id::<String>(), FieldType::String);
    }

    #[test]
    fn test_field_type_to_string() {
        assert_eq!(FieldType::Int.as_str(), "Int");
        assert_eq!(FieldType::Double.as_str(), "Double");
        assert_eq!(FieldType::String.as_str(), "String");
        assert_eq!(FieldType::Unknown.as_str(), "Unknown");
    }

    #[test]
    fn test_schema_def_creation() {
        let mut schema: SchemaDef = HashMap::new();
        schema.insert("name".to_string(), FieldType::String);
        schema.insert("age".to_string(), FieldType::Int);
        schema.insert("score".to_string(), FieldType::Double);

        assert_eq!(schema.len(), 3);
        assert_eq!(schema.get("name"), Some(&FieldType::String));
        assert_eq!(schema.get("age"), Some(&FieldType::Int));
        assert_eq!(schema.get("score"), Some(&FieldType::Double));
    }

    #[test]
    fn test_schema_def_contains() {
        let mut schema: SchemaDef = HashMap::new();
        schema.insert("name".to_string(), FieldType::String);
        schema.insert("age".to_string(), FieldType::Int);

        assert!(schema.contains_key("name"));
        assert!(schema.contains_key("age"));
        assert!(!schema.contains_key("score"));
    }
}
