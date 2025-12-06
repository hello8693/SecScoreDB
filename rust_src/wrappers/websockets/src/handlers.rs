//! WebSocket API handlers

use crate::errors::ApiError;
use crate::json_utils::{
    ensure_schema_ready, evaluate_logic_node, materialize_entity_data, parse_schema,
    require_number, to_lower_copy,
};
use crate::protocol::RequestContext;
use secscoredb::{Event, EventType, FieldType, Permission, SchemaDef, User, INVALID_ID};
use serde_json::{json, Value};

// ============================================================
// System Handler
// ============================================================

pub fn handle_system(action: &str, payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let action_lower = to_lower_copy(action);

    if action_lower == "commit" {
        ctx.db
            .commit()
            .map_err(|e| ApiError::internal(format!("Commit failed: {}", e)))?;
        return Ok(json!({"committed": true}));
    }

    if action_lower != "define" {
        return Err(ApiError::bad_request(format!(
            "Unsupported system action: {}",
            action
        )));
    }

    let target = payload
        .get("target")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("payload.target must be string."))?;

    let schema_json = payload
        .get("schema")
        .ok_or_else(|| ApiError::bad_request("payload.schema is required."))?;

    let schema = parse_schema(schema_json)?;
    let target_lower = to_lower_copy(target);

    match target_lower.as_str() {
        "student" => {
            ctx.db.init_student_schema(schema.clone());
        }
        "group" => {
            ctx.db.init_group_schema(schema.clone());
        }
        _ => {
            return Err(ApiError::bad_request("target must be 'student' or 'group'."));
        }
    }

    Ok(json!({
        "target": target_lower,
        "fields": schema.len()
    }))
}

// ============================================================
// Student Handler
// ============================================================

pub fn handle_student(action: &str, payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let schema = ctx.db.student_schema().clone();
    let action_lower = to_lower_copy(action);

    match action_lower.as_str() {
        "create" => handle_student_create(payload, &schema, ctx),
        "query" => handle_student_query(payload, &schema, ctx),
        "update" => handle_student_update(payload, &schema, ctx),
        "delete" => handle_student_delete(payload, ctx),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported student action: {}",
            action
        ))),
    }
}

fn handle_student_create(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "student")?;

    let items = payload
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| ApiError::bad_request("payload.items must be an array."))?;

    let mut results = Vec::new();
    let mut success_count = 0;

    for item in items {
        let index = item.get("index").and_then(|v| v.as_i64()).unwrap_or(0) as i32;

        let result = (|| -> Result<i32, ApiError> {
            let data = item
                .get("data")
                .ok_or_else(|| ApiError::bad_request("Each item must include data."))?;

            let id = if item.get("id").is_none() || item.get("id").map_or(false, |v| v.is_null()) {
                ctx.db.allocate_student_id()
            } else {
                item.get("id")
                    .and_then(|v| v.as_i64())
                    .map(|v| v as i32)
                    .ok_or_else(|| ApiError::unprocessable("id must be null or integer."))?
            };

            let mut wrapper = ctx
                .db
                .create_student(id)
                .map_err(|e| ApiError::bad_request(e.to_string()))?;

            assign_dynamic_fields(&mut wrapper, data, schema)?;

            Ok(id)
        })();

        match result {
            Ok(id) => {
                results.push(json!({"index": index, "success": true, "id": id}));
                success_count += 1;
            }
            Err(e) => {
                results.push(json!({"index": index, "success": false, "message": e.message}));
            }
        }
    }

    if success_count > 0 {
        let _ = ctx.db.commit();
    }

    Ok(json!({
        "count": success_count,
        "results": results
    }))
}

fn handle_student_query(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "student")?;

    let limit = payload
        .get("limit")
        .and_then(|v| v.as_u64())
        .map(|v| if v == 0 { usize::MAX } else { v as usize })
        .unwrap_or(usize::MAX);

    let logic_node = payload.get("logic");

    let mut items = Vec::new();
    for (id, entity) in ctx.db.students() {
        let data = materialize_entity_data(entity, schema);

        let matched = if let Some(node) = logic_node {
            if node.is_null() {
                true
            } else {
                evaluate_logic_node(&data, node, schema)?
            }
        } else {
            true
        };

        if matched {
            items.push(json!({"id": id, "data": data}));
            if items.len() >= limit {
                break;
            }
        }
    }

    Ok(json!({"items": items}))
}

fn handle_student_update(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "student")?;

    let id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("payload.id must be integer."))?;

    let set_data = payload
        .get("set")
        .ok_or_else(|| ApiError::bad_request("payload.set is required."))?;

    let mut wrapper = ctx
        .db
        .get_student(id)
        .map_err(|e| ApiError::not_found(e.to_string()))?;

    assign_dynamic_fields(&mut wrapper, set_data, schema)?;

    let _ = ctx.db.commit();

    Ok(json!({"id": id, "updated": true}))
}

fn handle_student_delete(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("payload.id must be integer."))?;

    if !ctx.db.delete_student(id) {
        return Err(ApiError::not_found("student id not found."));
    }

    let _ = ctx.db.commit();

    Ok(json!({"id": id, "deleted": true}))
}

// ============================================================
// Group Handler
// ============================================================

pub fn handle_group(action: &str, payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let schema = ctx.db.group_schema().clone();
    let action_lower = to_lower_copy(action);

    match action_lower.as_str() {
        "create" => handle_group_create(payload, &schema, ctx),
        "query" => handle_group_query(payload, &schema, ctx),
        "update" => handle_group_update(payload, &schema, ctx),
        "delete" => handle_group_delete(payload, ctx),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported group action: {}",
            action
        ))),
    }
}

fn handle_group_create(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "group")?;

    let items = payload
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| ApiError::bad_request("payload.items must be an array."))?;

    let mut results = Vec::new();
    let mut success_count = 0;

    for item in items {
        let index = item.get("index").and_then(|v| v.as_i64()).unwrap_or(0) as i32;

        let result = (|| -> Result<i32, ApiError> {
            let data = item
                .get("data")
                .ok_or_else(|| ApiError::bad_request("Each item must include data."))?;

            let id = if item.get("id").is_none() || item.get("id").map_or(false, |v| v.is_null()) {
                ctx.db.allocate_group_id()
            } else {
                item.get("id")
                    .and_then(|v| v.as_i64())
                    .map(|v| v as i32)
                    .ok_or_else(|| ApiError::unprocessable("id must be null or integer."))?
            };

            let mut wrapper = ctx
                .db
                .create_group(id)
                .map_err(|e| ApiError::bad_request(e.to_string()))?;

            assign_dynamic_fields(&mut wrapper, data, schema)?;

            Ok(id)
        })();

        match result {
            Ok(id) => {
                results.push(json!({"index": index, "success": true, "id": id}));
                success_count += 1;
            }
            Err(e) => {
                results.push(json!({"index": index, "success": false, "message": e.message}));
            }
        }
    }

    if success_count > 0 {
        let _ = ctx.db.commit();
    }

    Ok(json!({
        "count": success_count,
        "results": results
    }))
}

fn handle_group_query(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "group")?;

    let limit = payload
        .get("limit")
        .and_then(|v| v.as_u64())
        .map(|v| if v == 0 { usize::MAX } else { v as usize })
        .unwrap_or(usize::MAX);

    let logic_node = payload.get("logic");

    let mut items = Vec::new();
    for (id, entity) in ctx.db.groups() {
        let data = materialize_entity_data(entity, schema);

        let matched = if let Some(node) = logic_node {
            if node.is_null() {
                true
            } else {
                evaluate_logic_node(&data, node, schema)?
            }
        } else {
            true
        };

        if matched {
            items.push(json!({"id": id, "data": data}));
            if items.len() >= limit {
                break;
            }
        }
    }

    Ok(json!({"items": items}))
}

fn handle_group_update(
    payload: &Value,
    schema: &SchemaDef,
    ctx: &mut RequestContext,
) -> Result<Value, ApiError> {
    ensure_schema_ready(schema, "group")?;

    let id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("payload.id must be integer."))?;

    let set_data = payload
        .get("set")
        .ok_or_else(|| ApiError::bad_request("payload.set is required."))?;

    let mut wrapper = ctx
        .db
        .get_group(id)
        .map_err(|e| ApiError::not_found(e.to_string()))?;

    assign_dynamic_fields(&mut wrapper, set_data, schema)?;

    let _ = ctx.db.commit();

    Ok(json!({"id": id, "updated": true}))
}

fn handle_group_delete(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("payload.id must be integer."))?;

    if !ctx.db.delete_group(id) {
        return Err(ApiError::not_found("group id not found."));
    }

    let _ = ctx.db.commit();

    Ok(json!({"id": id, "deleted": true}))
}

// ============================================================
// Event Handler
// ============================================================

pub fn handle_event(action: &str, payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let action_lower = to_lower_copy(action);

    match action_lower.as_str() {
        "create" => handle_event_create(payload, ctx),
        "update" => handle_event_update(payload, ctx),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported event action: {}",
            action
        ))),
    }
}

fn parse_event_type(type_val: i32) -> Result<EventType, ApiError> {
    match type_val {
        1 => Ok(EventType::Student),
        2 => Ok(EventType::Group),
        _ => Err(ApiError::unprocessable(
            "event.type must be 1 (student) or 2 (group).",
        )),
    }
}

fn handle_event_create(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    // Check that id is null (for auto generation)
    if let Some(id_val) = payload.get("id") {
        if !id_val.is_null() {
            return Err(ApiError::unprocessable(
                "event.id must be null for auto generation.",
            ));
        }
    }

    let event_type = payload
        .get("type")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("event.type must be integer."))?;

    let ref_id = payload
        .get("ref_id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("event.ref_id must be integer."))?;

    let desc = payload
        .get("desc")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("event.desc must be string."))?;

    let val_prev = payload
        .get("val_prev")
        .ok_or_else(|| ApiError::bad_request("event.val_prev is required."))?;

    let val_curr = payload
        .get("val_curr")
        .ok_or_else(|| ApiError::bad_request("event.val_curr is required."))?;

    let prev = require_number(val_prev, "val_prev")?;
    let curr = require_number(val_curr, "val_curr")?;

    let evt = Event::with_params(
        INVALID_ID,
        parse_event_type(event_type)?,
        ref_id,
        desc.to_string(),
        1, // operate_person - not provided in API
        (curr - prev).round() as i32,
    );

    let timestamp = evt.get_event_time().timestamp();

    let id = ctx.db.add_event(evt);
    let _ = ctx.db.commit();

    Ok(json!({"id": id, "timestamp": timestamp}))
}

fn handle_event_update(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("event.id must be integer."))?;

    let erased = payload
        .get("erased")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| ApiError::bad_request("event.erased must be boolean."))?;

    ctx.db
        .set_event_erased(id, erased)
        .map_err(|e| ApiError::not_found(e.to_string()))?;

    let _ = ctx.db.commit();

    Ok(json!({"id": id, "erased": erased}))
}

// ============================================================
// User Handler
// ============================================================

pub fn handle_user(action: &str, payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let action_lower = to_lower_copy(action);

    match action_lower.as_str() {
        "login" => handle_user_login(payload, ctx),
        "logout" => handle_user_logout(ctx),
        "current" => handle_user_current(ctx),
        "create" => handle_user_create(payload, ctx),
        "delete" => handle_user_delete(payload, ctx),
        "update" => handle_user_update(payload, ctx),
        "query" | "list" => handle_user_query(ctx),
        _ => Err(ApiError::bad_request(format!(
            "Unsupported user action: {}",
            action
        ))),
    }
}

fn permission_to_json_string(perm: Permission) -> String {
    if perm == Permission::ROOT {
        return "root".to_string();
    }
    if perm == Permission::NONE {
        return "none".to_string();
    }

    let mut parts = Vec::new();
    if perm.has_permission(Permission::READ) {
        parts.push("read");
    }
    if perm.has_permission(Permission::WRITE) {
        parts.push("write");
    }
    if perm.has_permission(Permission::DELETE) {
        parts.push("delete");
    }

    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(",")
    }
}

fn parse_permission_from_json(val: &Value) -> Result<Permission, ApiError> {
    if let Some(s) = val.as_str() {
        let s_lower = s.to_lowercase();
        return Ok(match s_lower.as_str() {
            "root" => Permission::ROOT,
            "none" => Permission::NONE,
            "read" => Permission::READ,
            "write" => Permission::WRITE,
            "delete" => Permission::DELETE,
            _ => {
                let mut result = Permission::NONE;
                if s_lower.contains("read") {
                    result = result | Permission::READ;
                }
                if s_lower.contains("write") {
                    result = result | Permission::WRITE;
                }
                if s_lower.contains("delete") {
                    result = result | Permission::DELETE;
                }
                result
            }
        });
    }

    if let Some(arr) = val.as_array() {
        let mut result = Permission::NONE;
        for p in arr {
            if let Some(s) = p.as_str() {
                let s_lower = s.to_lowercase();
                match s_lower.as_str() {
                    "read" => result = result | Permission::READ,
                    "write" => result = result | Permission::WRITE,
                    "delete" => result = result | Permission::DELETE,
                    "root" => return Ok(Permission::ROOT),
                    _ => {}
                }
            }
        }
        return Ok(result);
    }

    Err(ApiError::unprocessable(
        "permission must be a string or array of strings.",
    ))
}

fn handle_user_login(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    let username = payload
        .get("username")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("payload.username must be string."))?;

    let password = payload
        .get("password")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("payload.password must be string."))?;

    let user_manager = ctx.db.user_manager();
    if let Some(user) = user_manager.find_user_by_username(username) {
        if user.is_active() && user_manager.verify_password(user.get_id(), password) {
            let user_id = user.get_id();
            let user_info = json!({
                "id": user.get_id(),
                "username": user.get_username(),
                "permission": permission_to_json_string(user.get_permission())
            });
            ctx.login(user_id);
            return Ok(json!({
                "success": true,
                "user": user_info
            }));
        }
    }

    Err(ApiError::unauthorized("Invalid username or password."))
}

fn handle_user_logout(ctx: &mut RequestContext) -> Result<Value, ApiError> {
    ctx.logout();
    Ok(json!({"success": true}))
}

fn handle_user_current(ctx: &mut RequestContext) -> Result<Value, ApiError> {
    if !ctx.is_logged_in() {
        return Ok(json!({"logged_in": false}));
    }

    let user_id = ctx.current_user_id.unwrap();
    let user_manager = ctx.db.user_manager();

    if let Some(user) = user_manager.find_user_by_id(user_id) {
        return Ok(json!({
            "logged_in": true,
            "user": {
                "id": user.get_id(),
                "username": user.get_username(),
                "permission": permission_to_json_string(user.get_permission()),
                "active": user.is_active()
            }
        }));
    }

    // User has been deleted
    ctx.logout();
    Ok(json!({"logged_in": false}))
}

fn handle_user_create(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    if !ctx.is_logged_in() {
        return Err(ApiError::unauthorized("Login required."));
    }

    let current_user_id = ctx.current_user_id.unwrap();
    let user_manager = ctx.db.user_manager();

    let is_root = user_manager
        .find_user_by_id(current_user_id)
        .map_or(false, |u| u.has_permission(Permission::ROOT));

    if !is_root {
        return Err(ApiError::forbidden("Only root user can create new users."));
    }

    let username = payload
        .get("username")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("payload.username must be string."))?;

    let password = payload
        .get("password")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("payload.password must be string."))?;

    let perm = if let Some(p) = payload.get("permission") {
        parse_permission_from_json(p)?
    } else {
        Permission::READ
    };

    let user_manager = ctx.db.user_manager_mut();
    let new_id = user_manager.get_next_user_id();
    let password_hash = secscoredb::UserManager::hash_password(password);
    let new_user = User::with_params(new_id, username.to_string(), password_hash, perm);

    user_manager
        .add_user(new_user)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;

    let _ = user_manager.commit();

    Ok(json!({
        "success": true,
        "user": {
            "id": new_id,
            "username": username,
            "permission": permission_to_json_string(perm)
        }
    }))
}

fn handle_user_delete(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    if !ctx.is_logged_in() {
        return Err(ApiError::unauthorized("Login required."));
    }

    let current_user_id = ctx.current_user_id.unwrap();
    let user_manager = ctx.db.user_manager();

    let is_root = user_manager
        .find_user_by_id(current_user_id)
        .map_or(false, |u| u.has_permission(Permission::ROOT));

    if !is_root {
        return Err(ApiError::forbidden("Only root user can delete users."));
    }

    let user_id = if let Some(id) = payload.get("id").and_then(|v| v.as_i64()) {
        id as i32
    } else if let Some(username) = payload.get("username").and_then(|v| v.as_str()) {
        user_manager
            .find_user_by_username(username)
            .map(|u| u.get_id())
            .ok_or_else(|| ApiError::not_found("User not found."))?
    } else {
        return Err(ApiError::bad_request(
            "payload.id (integer) or payload.username (string) is required.",
        ));
    };

    if user_id == current_user_id {
        return Err(ApiError::bad_request("Cannot delete yourself."));
    }

    let user_manager = ctx.db.user_manager_mut();
    if !user_manager.remove_user(user_id) {
        return Err(ApiError::not_found("User not found."));
    }

    let _ = user_manager.commit();

    Ok(json!({"success": true, "deleted": true}))
}

fn handle_user_update(payload: &Value, ctx: &mut RequestContext) -> Result<Value, ApiError> {
    if !ctx.is_logged_in() {
        return Err(ApiError::unauthorized("Login required."));
    }

    let current_user_id = ctx.current_user_id.unwrap();

    let user_id = payload
        .get("id")
        .and_then(|v| v.as_i64())
        .map(|v| v as i32)
        .ok_or_else(|| ApiError::bad_request("payload.id must be integer."))?;

    let user_manager = ctx.db.user_manager();
    let is_root = user_manager
        .find_user_by_id(current_user_id)
        .map_or(false, |u| u.has_permission(Permission::ROOT));

    // Check if user exists
    if user_manager.find_user_by_id(user_id).is_none() {
        return Err(ApiError::not_found("User not found."));
    }

    let user_manager = ctx.db.user_manager_mut();

    // Update permission (requires root)
    if let Some(perm_val) = payload.get("permission") {
        if !is_root {
            return Err(ApiError::forbidden(
                "Only root user can modify permissions.",
            ));
        }
        let perm = parse_permission_from_json(perm_val)?;
        user_manager
            .update_user_permission(user_id, perm)
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
    }

    // Update password
    if let Some(new_password) = payload.get("new_password").and_then(|v| v.as_str()) {
        if user_id == current_user_id {
            // Changing own password requires old password
            let old_password = payload
                .get("old_password")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    ApiError::bad_request("old_password is required to change your own password.")
                })?;

            if !user_manager.verify_password(user_id, old_password) {
                return Err(ApiError::unauthorized("Old password is incorrect."));
            }
        } else if !is_root {
            return Err(ApiError::forbidden(
                "Only root user can change other users' passwords.",
            ));
        }

        user_manager
            .update_user_password(user_id, new_password)
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
    }

    // Update active status (requires root)
    if let Some(active) = payload.get("active").and_then(|v| v.as_bool()) {
        if !is_root {
            return Err(ApiError::forbidden(
                "Only root user can enable/disable users.",
            ));
        }
        if user_id == current_user_id && !active {
            return Err(ApiError::bad_request("Cannot disable yourself."));
        }
        user_manager
            .update_user_active(user_id, active)
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
    }

    let _ = user_manager.commit();

    Ok(json!({"success": true, "id": user_id}))
}

fn handle_user_query(ctx: &mut RequestContext) -> Result<Value, ApiError> {
    if !ctx.is_logged_in() {
        return Err(ApiError::unauthorized("Login required."));
    }

    let user_manager = ctx.db.user_manager();
    let mut users = Vec::new();

    for (id, user) in user_manager.all_users() {
        users.push(json!({
            "id": id,
            "username": user.get_username(),
            "permission": permission_to_json_string(user.get_permission()),
            "active": user.is_active()
        }));
    }

    Ok(json!({"users": users}))
}

// ============================================================
// Helper Functions
// ============================================================

fn assign_dynamic_fields<T: secscoredb::student::MetadataEntity>(
    wrapper: &mut secscoredb::DynamicWrapper<T>,
    data: &Value,
    schema: &SchemaDef,
) -> Result<(), ApiError> {
    let obj = data
        .as_object()
        .ok_or_else(|| ApiError::bad_request("data must be an object."))?;

    for (field, value) in obj {
        let field_type = schema.get(field).ok_or_else(|| {
            ApiError::unprocessable(format!("Field '{}' is not defined in schema.", field))
        })?;

        match field_type {
            FieldType::String => {
                let v = value.as_str().ok_or_else(|| {
                    ApiError::unprocessable(format!("Field '{}' requires string value.", field))
                })?;
                wrapper.set_string(field, v).map_err(|e| {
                    ApiError::unprocessable(e.to_string())
                })?;
            }
            FieldType::Int => {
                let v = value.as_i64().ok_or_else(|| {
                    ApiError::unprocessable(format!("Field '{}' requires integer value.", field))
                })?;
                wrapper.set_int(field, v).map_err(|e| {
                    ApiError::unprocessable(e.to_string())
                })?;
            }
            FieldType::Double => {
                let v = value.as_f64().ok_or_else(|| {
                    ApiError::unprocessable(format!("Field '{}' requires numeric value.", field))
                })?;
                wrapper.set_double(field, v).map_err(|e| {
                    ApiError::unprocessable(e.to_string())
                })?;
            }
            FieldType::Unknown => {
                return Err(ApiError::unprocessable(format!(
                    "Unsupported field type for '{}'.",
                    field
                )));
            }
        }
    }

    Ok(())
}
