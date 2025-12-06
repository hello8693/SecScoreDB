//! User entity definition

use crate::permission::Permission;
use serde::{Deserialize, Serialize};

/// User entity class
///
/// Each user has a unique ID and username, along with associated permissions.
/// Supports password verification (stores password hash).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    id: i32,
    username: String,
    password_hash: String,
    permission: Permission,
    active: bool,
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: 0,
            username: String::new(),
            password_hash: String::new(),
            permission: Permission::NONE,
            active: true,
        }
    }
}

impl User {
    /// Create a new user with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a user with specified parameters
    pub fn with_params(id: i32, username: String, password_hash: String, permission: Permission) -> Self {
        Self {
            id,
            username,
            password_hash,
            permission,
            active: true,
        }
    }

    /// Create a user with default READ permission
    pub fn with_default_permission(id: i32, username: String, password_hash: String) -> Self {
        Self::with_params(id, username, password_hash, Permission::READ)
    }

    // Getters / Setters

    /// Get the user ID
    pub fn get_id(&self) -> i32 {
        self.id
    }

    /// Set the user ID
    pub fn set_id(&mut self, id: i32) {
        self.id = id;
    }

    /// Get the username
    pub fn get_username(&self) -> &str {
        &self.username
    }

    /// Set the username
    pub fn set_username(&mut self, username: String) {
        self.username = username;
    }

    /// Get the password hash
    pub fn get_password_hash(&self) -> &str {
        &self.password_hash
    }

    /// Set the password hash
    pub fn set_password_hash(&mut self, hash: String) {
        self.password_hash = hash;
    }

    /// Get the permission
    pub fn get_permission(&self) -> Permission {
        self.permission
    }

    /// Set the permission
    pub fn set_permission(&mut self, perm: Permission) {
        self.permission = perm;
    }

    /// Check if the user is active
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Set the active status
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    // Permission check methods

    /// Check if the user has the specified permission
    pub fn has_permission(&self, required: Permission) -> bool {
        self.permission.has_permission(required)
    }

    /// Check if the user is root
    pub fn is_root(&self) -> bool {
        self.permission == Permission::ROOT
    }

    /// Check if the user can read
    pub fn can_read(&self) -> bool {
        self.has_permission(Permission::READ)
    }

    /// Check if the user can write
    pub fn can_write(&self) -> bool {
        self.has_permission(Permission::WRITE)
    }

    /// Check if the user can delete
    pub fn can_delete(&self) -> bool {
        self.has_permission(Permission::DELETE)
    }

    // Permission modification methods

    /// Add a permission
    pub fn add_permission(&mut self, perm: Permission) {
        self.permission = self.permission.add_permission(perm);
    }

    /// Remove a permission
    pub fn remove_permission(&mut self, perm: Permission) {
        self.permission = self.permission.remove_permission(perm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_construction() {
        let u = User::new();
        assert_eq!(u.get_id(), 0);
        assert!(u.get_username().is_empty());
        assert!(u.get_password_hash().is_empty());
        assert_eq!(u.get_permission(), Permission::NONE);
        assert!(u.is_active());
    }

    #[test]
    fn test_parameterized_construction() {
        let u = User::with_params(1, "admin".to_string(), "hash123".to_string(), Permission::ROOT);

        assert_eq!(u.get_id(), 1);
        assert_eq!(u.get_username(), "admin");
        assert_eq!(u.get_password_hash(), "hash123");
        assert_eq!(u.get_permission(), Permission::ROOT);
        assert!(u.is_active());
    }

    #[test]
    fn test_default_permission_is_read() {
        let u = User::with_default_permission(1, "reader".to_string(), "hash".to_string());
        assert_eq!(u.get_permission(), Permission::READ);
    }

    #[test]
    fn test_setters_and_getters() {
        let mut u = User::new();

        u.set_id(42);
        assert_eq!(u.get_id(), 42);

        u.set_username("testuser".to_string());
        assert_eq!(u.get_username(), "testuser");

        u.set_password_hash("newhash".to_string());
        assert_eq!(u.get_password_hash(), "newhash");

        u.set_permission(Permission::READ_WRITE);
        assert_eq!(u.get_permission(), Permission::READ_WRITE);

        u.set_active(false);
        assert!(!u.is_active());
    }

    #[test]
    fn test_permission_checks() {
        let u = User::with_params(1, "user".to_string(), "hash".to_string(), Permission::READ_WRITE);

        assert!(u.has_permission(Permission::READ));
        assert!(u.has_permission(Permission::WRITE));
        assert!(!u.has_permission(Permission::DELETE));
        assert!(!u.is_root());
        assert!(u.can_read());
        assert!(u.can_write());
        assert!(!u.can_delete());
    }

    #[test]
    fn test_root_user_has_all_permissions() {
        let u = User::with_params(1, "root".to_string(), "hash".to_string(), Permission::ROOT);

        assert!(u.is_root());
        assert!(u.can_read());
        assert!(u.can_write());
        assert!(u.can_delete());
        assert!(u.has_permission(Permission::ROOT));
    }

    #[test]
    fn test_add_permission() {
        let mut u = User::with_params(1, "user".to_string(), "hash".to_string(), Permission::READ);

        assert!(u.can_read());
        assert!(!u.can_write());

        u.add_permission(Permission::WRITE);
        assert!(u.can_read());
        assert!(u.can_write());
        assert_eq!(u.get_permission(), Permission::READ_WRITE);
    }

    #[test]
    fn test_remove_permission() {
        let mut u = User::with_params(1, "user".to_string(), "hash".to_string(), Permission::ROOT);

        u.remove_permission(Permission::DELETE);
        assert!(u.can_read());
        assert!(u.can_write());
        assert!(!u.can_delete());
        assert!(!u.is_root());
    }
}
