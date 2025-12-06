//! Dynamic field access wrapper

use crate::schema::{FieldType, SchemaDef};
use crate::student::MetadataEntity;
use std::fmt;

/// Error type for dynamic field operations
#[derive(Debug)]
pub enum DynamicFieldError {
    FieldNotFound(String),
    TypeMismatch { field: String, expected: FieldType, got: FieldType },
    ParseError { field: String, message: String },
    EmptyValue(String),
}

impl fmt::Display for DynamicFieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DynamicFieldError::FieldNotFound(field) => {
                write!(f, "Field '{}' is not defined in the Schema.", field)
            }
            DynamicFieldError::TypeMismatch { field, expected, got } => {
                write!(
                    f,
                    "Type mismatch for field '{}'. Expected {}, got {}.",
                    field, expected, got
                )
            }
            DynamicFieldError::ParseError { field, message } => {
                write!(f, "Parse error for field '{}': {}", field, message)
            }
            DynamicFieldError::EmptyValue(field) => {
                write!(
                    f,
                    "Value for field '{}' is empty, cannot convert to number.",
                    field
                )
            }
        }
    }
}

impl std::error::Error for DynamicFieldError {}

/// Dynamic field access wrapper
///
/// Provides type-safe field access based on Schema
pub struct DynamicWrapper<'a, T: MetadataEntity> {
    entity: &'a mut T,
    schema: &'a SchemaDef,
}

impl<'a, T: MetadataEntity> DynamicWrapper<'a, T> {
    /// Create a new DynamicWrapper
    pub fn new(entity: &'a mut T, schema: &'a SchemaDef) -> Self {
        Self { entity, schema }
    }

    /// Get a reference to the underlying entity
    pub fn get_entity(&self) -> &T {
        self.entity
    }

    /// Get a mutable reference to the underlying entity
    pub fn get_mutable_entity(&mut self) -> &mut T {
        self.entity
    }

    /// Get a field as a string
    pub fn get_string(&self, key: &str) -> Result<String, DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::String {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: FieldType::String,
                got: *schema_entry,
            });
        }

        Ok(self.entity.get_metadata_value(key))
    }

    /// Get a field as an integer
    pub fn get_int(&self, key: &str) -> Result<i64, DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::Int {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: FieldType::Int,
                got: *schema_entry,
            });
        }

        let str_val = self.entity.get_metadata_value(key);
        if str_val.is_empty() {
            return Err(DynamicFieldError::EmptyValue(key.to_string()));
        }

        str_val.parse::<i64>().map_err(|e| DynamicFieldError::ParseError {
            field: key.to_string(),
            message: e.to_string(),
        })
    }

    /// Get a field as a double
    pub fn get_double(&self, key: &str) -> Result<f64, DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::Double {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: FieldType::Double,
                got: *schema_entry,
            });
        }

        let str_val = self.entity.get_metadata_value(key);
        if str_val.is_empty() {
            return Err(DynamicFieldError::EmptyValue(key.to_string()));
        }

        str_val.parse::<f64>().map_err(|e| DynamicFieldError::ParseError {
            field: key.to_string(),
            message: e.to_string(),
        })
    }

    /// Set a string field
    pub fn set_string(&mut self, key: &str, value: &str) -> Result<(), DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::String {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: *schema_entry,
                got: FieldType::String,
            });
        }

        self.entity.set_metadata_value(key, value);
        Ok(())
    }

    /// Set an integer field
    pub fn set_int(&mut self, key: &str, value: i64) -> Result<(), DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::Int {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: *schema_entry,
                got: FieldType::Int,
            });
        }

        self.entity.set_metadata_value(key, &value.to_string());
        Ok(())
    }

    /// Set a double field
    pub fn set_double(&mut self, key: &str, value: f64) -> Result<(), DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        if *schema_entry != FieldType::Double {
            return Err(DynamicFieldError::TypeMismatch {
                field: key.to_string(),
                expected: *schema_entry,
                got: FieldType::Double,
            });
        }

        self.entity.set_metadata_value(key, &value.to_string());
        Ok(())
    }

    /// Set a field with automatic type detection from schema
    pub fn set_value(&mut self, key: &str, value: &str) -> Result<(), DynamicFieldError> {
        let schema_entry = self.schema.get(key).ok_or_else(|| {
            DynamicFieldError::FieldNotFound(key.to_string())
        })?;

        // Validate the value based on type
        match schema_entry {
            FieldType::Int => {
                // Validate that it's a valid integer
                value.parse::<i64>().map_err(|e| DynamicFieldError::ParseError {
                    field: key.to_string(),
                    message: e.to_string(),
                })?;
            }
            FieldType::Double => {
                // Validate that it's a valid double
                value.parse::<f64>().map_err(|e| DynamicFieldError::ParseError {
                    field: key.to_string(),
                    message: e.to_string(),
                })?;
            }
            FieldType::String => {
                // No validation needed for strings
            }
            FieldType::Unknown => {
                return Err(DynamicFieldError::TypeMismatch {
                    field: key.to_string(),
                    expected: FieldType::Unknown,
                    got: FieldType::String,
                });
            }
        }

        self.entity.set_metadata_value(key, value);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::student::Student;

    fn create_test_schema() -> SchemaDef {
        let mut schema = SchemaDef::new();
        schema.insert("name".to_string(), FieldType::String);
        schema.insert("age".to_string(), FieldType::Int);
        schema.insert("score".to_string(), FieldType::Double);
        schema
    }

    #[test]
    fn test_set_and_get_string() {
        let schema = create_test_schema();
        let mut student = Student::new();

        {
            let mut wrapper = DynamicWrapper::new(&mut student, &schema);
            wrapper.set_string("name", "Alice").unwrap();
        }

        let wrapper = DynamicWrapper::new(&mut student, &schema);
        assert_eq!(wrapper.get_string("name").unwrap(), "Alice");
    }

    #[test]
    fn test_set_and_get_int() {
        let schema = create_test_schema();
        let mut student = Student::new();

        {
            let mut wrapper = DynamicWrapper::new(&mut student, &schema);
            wrapper.set_int("age", 20).unwrap();
        }

        let wrapper = DynamicWrapper::new(&mut student, &schema);
        assert_eq!(wrapper.get_int("age").unwrap(), 20);
    }

    #[test]
    fn test_set_and_get_double() {
        let schema = create_test_schema();
        let mut student = Student::new();

        {
            let mut wrapper = DynamicWrapper::new(&mut student, &schema);
            wrapper.set_double("score", 95.5).unwrap();
        }

        let wrapper = DynamicWrapper::new(&mut student, &schema);
        assert!((wrapper.get_double("score").unwrap() - 95.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_field_not_found() {
        let schema = create_test_schema();
        let mut student = Student::new();
        let wrapper = DynamicWrapper::new(&mut student, &schema);

        let result = wrapper.get_string("nonexistent");
        assert!(matches!(result, Err(DynamicFieldError::FieldNotFound(_))));
    }

    #[test]
    fn test_type_mismatch() {
        let schema = create_test_schema();
        let mut student = Student::new();
        let wrapper = DynamicWrapper::new(&mut student, &schema);

        // Try to get "name" as an int (it's a string)
        let result = wrapper.get_int("name");
        assert!(matches!(result, Err(DynamicFieldError::TypeMismatch { .. })));
    }

    #[test]
    fn test_empty_value() {
        let schema = create_test_schema();
        let mut student = Student::new();
        let wrapper = DynamicWrapper::new(&mut student, &schema);

        // age is not set, should return EmptyValue error
        let result = wrapper.get_int("age");
        assert!(matches!(result, Err(DynamicFieldError::EmptyValue(_))));
    }
}
