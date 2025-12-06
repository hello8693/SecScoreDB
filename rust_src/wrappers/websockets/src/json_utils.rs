//! JSON utility functions

use crate::errors::ApiError;
use secscoredb::{FieldType, SchemaDef};
use serde_json::Value;

/// Convert a string to lowercase
pub fn to_lower_copy(s: &str) -> String {
    s.to_lowercase()
}

/// Convert a string to uppercase
pub fn to_upper_copy(s: &str) -> String {
    s.to_uppercase()
}

/// Parse a field type from a string
pub fn parse_field_type(value: &str) -> Result<FieldType, ApiError> {
    let lower = value.to_lowercase();
    match lower.as_str() {
        "string" => Ok(FieldType::String),
        "int" => Ok(FieldType::Int),
        "double" => Ok(FieldType::Double),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported field type: {}",
            value
        ))),
    }
}

/// Ensure schema is initialized
pub fn ensure_schema_ready(schema: &SchemaDef, target: &str) -> Result<(), ApiError> {
    if schema.is_empty() {
        return Err(ApiError::unprocessable(format!(
            "{} schema is not defined.",
            target
        )));
    }
    Ok(())
}

/// Parse a schema from JSON
pub fn parse_schema(schema_json: &Value) -> Result<SchemaDef, ApiError> {
    let obj = schema_json.as_object().ok_or_else(|| {
        ApiError::bad_request("schema must be a non-empty object.")
    })?;

    if obj.is_empty() {
        return Err(ApiError::bad_request("schema must be a non-empty object."));
    }

    let mut schema = SchemaDef::new();
    for (field, type_node) in obj {
        let type_str = type_node.as_str().ok_or_else(|| {
            ApiError::bad_request(format!("Field type for '{}' must be string.", field))
        })?;
        schema.insert(field.clone(), parse_field_type(type_str)?);
    }

    Ok(schema)
}

/// Decode a stored value based on its type
pub fn decode_stored_value(raw: &str, field_type: FieldType) -> Option<Value> {
    match field_type {
        FieldType::String => Some(Value::String(raw.to_string())),
        FieldType::Int => raw.parse::<i64>().ok().map(Value::from),
        FieldType::Double => raw.parse::<f64>().ok().map(Value::from),
        FieldType::Unknown => None,
    }
}

/// Require a value to be a number
pub fn require_number(value: &Value, context: &str) -> Result<f64, ApiError> {
    value.as_f64().ok_or_else(|| {
        ApiError::unprocessable(format!("{} must be numeric.", context))
    })
}

/// Compare two numbers with an operator
pub fn compare_numbers(lhs: f64, rhs: f64, op: &str) -> Result<bool, ApiError> {
    match op {
        "==" => Ok(lhs == rhs),
        "!=" => Ok(lhs != rhs),
        ">" => Ok(lhs > rhs),
        ">=" => Ok(lhs >= rhs),
        "<" => Ok(lhs < rhs),
        "<=" => Ok(lhs <= rhs),
        _ => Err(ApiError::unprocessable(format!(
            "Unsupported numeric operator: {}",
            op
        ))),
    }
}

/// Compare two strings with an operator
pub fn compare_strings(lhs: &str, rhs: &str, op_lower: &str) -> Result<bool, ApiError> {
    match op_lower {
        "==" => Ok(lhs == rhs),
        "!=" => Ok(lhs != rhs),
        "contains" => Ok(lhs.contains(rhs)),
        "starts_with" => Ok(lhs.starts_with(rhs)),
        "ends_with" => Ok(lhs.ends_with(rhs)),
        _ => Err(ApiError::unprocessable(format!(
            "Unsupported string operator: {}",
            op_lower
        ))),
    }
}

/// Evaluate a logic node against entity data
pub fn evaluate_logic_node(
    entity_data: &Value,
    node: &Value,
    schema: &SchemaDef,
) -> Result<bool, ApiError> {
    let obj = node.as_object().ok_or_else(|| {
        ApiError::bad_request("logic node must be an object.")
    })?;

    // Leaf node: field comparison
    if obj.contains_key("field") {
        let field = obj
            .get("field")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("field must be a string."))?;
        
        let op_raw = obj
            .get("op")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("op must be a string."))?;
        
        let val = obj
            .get("val")
            .ok_or_else(|| ApiError::bad_request("Leaf rule is missing 'val'."))?;

        let field_type = schema.get(field).ok_or_else(|| {
            ApiError::unprocessable(format!("Field '{}' is not defined in schema.", field))
        })?;

        let entity_value = match entity_data.get(field) {
            Some(v) => v,
            None => return Ok(false),
        };

        match field_type {
            FieldType::String => {
                let lhs = entity_value.as_str().ok_or_else(|| {
                    ApiError::unprocessable("String comparison requires string operands.")
                })?;
                let rhs = val.as_str().ok_or_else(|| {
                    ApiError::unprocessable("String comparison requires string operands.")
                })?;
                compare_strings(lhs, rhs, &op_raw.to_lowercase())
            }
            FieldType::Int | FieldType::Double => {
                let lhs_val = require_number(entity_value, field)?;
                let rhs_val = require_number(val, "val")?;
                compare_numbers(lhs_val, rhs_val, op_raw)
            }
            FieldType::Unknown => Err(ApiError::unprocessable("Unsupported field type in logic rule.")),
        }
    } else {
        // Combination node: AND/OR
        let op = obj
            .get("op")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("op must be a string."))?
            .to_uppercase();
        
        let rules = obj
            .get("rules")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ApiError::bad_request("logic.rules must be a non-empty array."))?;

        if rules.is_empty() {
            return Err(ApiError::bad_request("logic.rules must be a non-empty array."));
        }

        match op.as_str() {
            "AND" => {
                for rule in rules {
                    if !evaluate_logic_node(entity_data, rule, schema)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            "OR" => {
                for rule in rules {
                    if evaluate_logic_node(entity_data, rule, schema)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            _ => Err(ApiError::bad_request(format!(
                "Unsupported logic operator: {}",
                op
            ))),
        }
    }
}

/// Materialize entity data to JSON
pub fn materialize_entity_data<T>(entity: &T, schema: &SchemaDef) -> Value
where
    T: secscoredb::student::MetadataEntity,
{
    let mut data = serde_json::Map::new();
    let meta = entity.get_metadata();

    for (field, field_type) in schema {
        if let Some(raw_value) = meta.get(field) {
            if let Some(decoded) = decode_stored_value(raw_value, *field_type) {
                data.insert(field.clone(), decoded);
            }
        }
    }

    Value::Object(data)
}
