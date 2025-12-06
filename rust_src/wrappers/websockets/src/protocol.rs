//! WebSocket protocol definitions and request handling

use crate::errors::ApiError;
use crate::handlers;
use crate::json_utils::to_lower_copy;
use secscoredb::SecScoreDB;
use serde_json::{json, Value};

/// WebSocket connection request context
///
/// Each connection has its own login state (current_user_id),
/// but shares the same database instance.
pub struct RequestContext<'a> {
    pub db: &'a mut SecScoreDB,
    pub current_user_id: Option<i32>,
}

impl<'a> RequestContext<'a> {
    pub fn is_logged_in(&self) -> bool {
        self.current_user_id.is_some()
    }

    pub fn login(&mut self, user_id: i32) {
        self.current_user_id = Some(user_id);
    }

    pub fn logout(&mut self) {
        self.current_user_id = None;
    }
}

/// Dispatch a request to the appropriate handler
pub fn dispatch(
    category: &str,
    action: &str,
    payload: &Value,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    let cat = to_lower_copy(category);

    match cat.as_str() {
        "system" => handlers::handle_system(action, payload, ctx),
        "student" => handlers::handle_student(action, payload, ctx),
        "group" => handlers::handle_group(action, payload, ctx),
        "event" => handlers::handle_event(action, payload, ctx),
        "user" => handlers::handle_user(action, payload, ctx),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported category: {}",
            category
        ))),
    }
}

/// Construct a success response
pub fn make_ok_response(seq: &str, data: Value) -> Value {
    let mut response = json!({
        "seq": seq,
        "status": "ok",
        "code": 200
    });

    if !data.is_null() {
        response["data"] = data;
    }

    response
}

/// Construct an error response
pub fn make_error_response(seq: &str, code: i32, message: &str) -> Value {
    json!({
        "seq": seq,
        "status": "error",
        "code": code,
        "message": message
    })
}

/// Process a WebSocket message and return a response
pub fn process_message(message: &str, ctx: &mut RequestContext) -> String {
    let mut seq = String::new();

    let result: Result<Value, ApiError> = (|| {
        let request: Value = serde_json::from_str(message).map_err(|e| {
            ApiError::bad_request(format!("Invalid JSON: {}", e))
        })?;

        seq = request
            .get("seq")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("seq is required and must be string."))?
            .to_string();

        let category = request
            .get("category")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("category is required."))?;

        let action = request
            .get("action")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ApiError::bad_request("action is required."))?;

        let payload = request
            .get("payload")
            .ok_or_else(|| ApiError::bad_request("payload is required."))?;

        if !payload.is_object() {
            return Err(ApiError::bad_request("payload must be an object."));
        }

        dispatch(category, action, payload, ctx)
    })();

    match result {
        Ok(data) => make_ok_response(&seq, data).to_string(),
        Err(e) => make_error_response(&seq, e.code, &e.message).to_string(),
    }
}
