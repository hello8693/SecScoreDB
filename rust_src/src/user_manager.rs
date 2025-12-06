//! User manager and permission system

use crate::file_helper::DataBaseFile;
use crate::permission::Permission;
use crate::user::User;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use thiserror::Error;

/// Permission denied exception
#[derive(Debug, Error)]
pub enum PermissionDeniedException {
    #[error("Permission denied: Operation '{operation}' requires {required} permission.")]
    OperationDenied { operation: String, required: String },

    #[error("{0}")]
    Custom(String),
}

impl PermissionDeniedException {
    pub fn operation_denied(operation: &str, required: Permission) -> Self {
        Self::OperationDenied {
            operation: operation.to_string(),
            required: required.to_detailed_string(),
        }
    }

    pub fn custom(msg: &str) -> Self {
        Self::Custom(msg.to_string())
    }
}

/// User manager
///
/// Responsible for user CRUD operations, permission verification, etc.
pub struct UserManager {
    user_db: DataBaseFile,
    users: HashMap<i32, User>,
    username_index: HashMap<String, i32>,
    max_user_id: i32,
    current_user_id: i32, // -1 means not logged in
}

impl UserManager {
    /// Create a new UserManager with the specified path
    pub fn new<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let db_path = path.as_ref().join("users.bin");
        let user_db = DataBaseFile::new(&db_path)?;
        let users = user_db.load_all::<User>()?;

        let mut manager = Self {
            user_db,
            users,
            username_index: HashMap::new(),
            max_user_id: 0,
            current_user_id: -1,
        };

        manager.rebuild_username_index();

        // Initialize max_user_id
        for id in manager.users.keys() {
            if *id > manager.max_user_id {
                manager.max_user_id = *id;
            }
        }

        // If no users exist, create the default root user
        if manager.users.is_empty() {
            manager.create_default_root_user();
        }

        Ok(manager)
    }

    /// Save user data to disk
    pub fn commit(&self) -> std::io::Result<()> {
        self.user_db.save_all(&self.users)
    }

    // Private helper methods

    fn rebuild_username_index(&mut self) {
        self.username_index.clear();
        for (id, user) in &self.users {
            self.username_index
                .insert(user.get_username().to_string(), *id);
        }
    }

    /// Hash a password with a salt
    pub fn hash_password(password: &str) -> String {
        let salted = format!("{}SSDB_SALT_2024", password);
        let mut hasher = DefaultHasher::new();
        salted.hash(&mut hasher);
        hasher.finish().to_string()
    }

    fn create_default_root_user(&mut self) {
        self.max_user_id += 1;
        let root_id = self.max_user_id;
        let root_user = User::with_params(
            root_id,
            "root".to_string(),
            Self::hash_password("root"),
            Permission::ROOT,
        );

        self.users.insert(root_id, root_user);
        self.username_index.insert("root".to_string(), root_id);

        println!("[UserManager] Created default root user (username: root, password: root)");
        println!("[UserManager] Please change the default password immediately!");
    }

    // User authentication

    /// User login
    /// Returns true if login is successful
    pub fn login(&mut self, username: &str, password: &str) -> bool {
        if let Some(&user_id) = self.username_index.get(username) {
            if let Some(user) = self.users.get(&user_id) {
                if !user.is_active() {
                    return false;
                }

                if user.get_password_hash() == Self::hash_password(password) {
                    self.current_user_id = user_id;
                    return true;
                }
            }
        }
        false
    }

    /// Logout the current user
    pub fn logout(&mut self) {
        self.current_user_id = -1;
    }

    /// Check if a user is logged in
    pub fn is_logged_in(&self) -> bool {
        self.current_user_id != -1
    }

    /// Get the current logged-in user
    pub fn get_current_user(&self) -> Option<&User> {
        if self.current_user_id == -1 {
            return None;
        }
        self.users.get(&self.current_user_id)
    }

    /// Get the current user ID
    pub fn get_current_user_id(&self) -> i32 {
        self.current_user_id
    }

    // Permission checks

    /// Check if the current user has the specified permission
    pub fn check_permission(&self, required: Permission) -> bool {
        if self.current_user_id == -1 {
            return false;
        }
        if let Some(user) = self.users.get(&self.current_user_id) {
            return user.has_permission(required);
        }
        false
    }

    /// Require the specified permission, throws an error if not met
    pub fn require_permission(
        &self,
        required: Permission,
        operation: &str,
    ) -> Result<(), PermissionDeniedException> {
        if !self.check_permission(required) {
            return Err(PermissionDeniedException::operation_denied(
                operation, required,
            ));
        }
        Ok(())
    }

    /// Check if the current user is root
    pub fn is_current_user_root(&self) -> bool {
        if self.current_user_id == -1 {
            return false;
        }
        if let Some(user) = self.users.get(&self.current_user_id) {
            return user.is_root();
        }
        false
    }

    // User management (requires root permission)

    /// Create a new user (requires root permission)
    pub fn create_user(
        &mut self,
        username: &str,
        password: &str,
        perm: Permission,
    ) -> Result<&User, PermissionDeniedException> {
        if !self.is_current_user_root() {
            return Err(PermissionDeniedException::custom(
                "Only root user can create new users.",
            ));
        }

        if self.username_index.contains_key(username) {
            return Err(PermissionDeniedException::custom(&format!(
                "Username '{}' already exists.",
                username
            )));
        }

        self.max_user_id += 1;
        let new_id = self.max_user_id;
        let new_user = User::with_params(
            new_id,
            username.to_string(),
            Self::hash_password(password),
            perm,
        );

        self.users.insert(new_id, new_user);
        self.username_index.insert(username.to_string(), new_id);

        Ok(self.users.get(&new_id).unwrap())
    }

    /// Delete a user by ID (requires root permission)
    pub fn delete_user(&mut self, user_id: i32) -> Result<bool, PermissionDeniedException> {
        if !self.is_current_user_root() {
            return Err(PermissionDeniedException::custom(
                "Only root user can delete users.",
            ));
        }

        if user_id == self.current_user_id {
            return Err(PermissionDeniedException::custom(
                "Cannot delete the currently logged-in user.",
            ));
        }

        if let Some(user) = self.users.remove(&user_id) {
            self.username_index.remove(user.get_username());
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Delete a user by username (requires root permission)
    pub fn delete_user_by_username(
        &mut self,
        username: &str,
    ) -> Result<bool, PermissionDeniedException> {
        if let Some(&user_id) = self.username_index.get(username) {
            self.delete_user(user_id)
        } else {
            Ok(false)
        }
    }

    /// Modify user permission (requires root permission)
    pub fn set_user_permission(
        &mut self,
        user_id: i32,
        perm: Permission,
    ) -> Result<(), PermissionDeniedException> {
        if !self.is_current_user_root() {
            return Err(PermissionDeniedException::custom(
                "Only root user can modify permissions.",
            ));
        }

        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_permission(perm);
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }

    /// Change password
    pub fn change_password(
        &mut self,
        user_id: i32,
        new_password: &str,
        old_password: &str,
    ) -> Result<(), PermissionDeniedException> {
        // Changing own password requires old password verification
        if user_id == self.current_user_id {
            if let Some(user) = self.users.get(&user_id) {
                if user.get_password_hash() != Self::hash_password(old_password) {
                    return Err(PermissionDeniedException::custom(
                        "Old password is incorrect.",
                    ));
                }
            }
        }
        // Changing other users' passwords requires root permission
        else if !self.is_current_user_root() {
            return Err(PermissionDeniedException::custom(
                "Only root user can change other users' passwords.",
            ));
        }

        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_password_hash(Self::hash_password(new_password));
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }

    /// Enable/disable user (requires root permission)
    pub fn set_user_active(
        &mut self,
        user_id: i32,
        active: bool,
    ) -> Result<(), PermissionDeniedException> {
        if !self.is_current_user_root() {
            return Err(PermissionDeniedException::custom(
                "Only root user can enable/disable users.",
            ));
        }

        if user_id == self.current_user_id && !active {
            return Err(PermissionDeniedException::custom(
                "Cannot disable the currently logged-in user.",
            ));
        }

        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_active(active);
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }

    // User queries

    /// Get a user by ID
    pub fn get_user(&self, user_id: i32) -> Option<&User> {
        self.users.get(&user_id)
    }

    /// Get a user by username
    pub fn get_user_by_username(&self, username: &str) -> Option<&User> {
        self.username_index
            .get(username)
            .and_then(|id| self.users.get(id))
    }

    /// Check if a user exists by ID
    pub fn has_user(&self, user_id: i32) -> bool {
        self.users.contains_key(&user_id)
    }

    /// Check if a user exists by username
    pub fn has_user_by_username(&self, username: &str) -> bool {
        self.username_index.contains_key(username)
    }

    /// Get all users
    pub fn all_users(&self) -> &HashMap<i32, User> {
        &self.users
    }

    /// Allocate a new user ID
    pub fn allocate_user_id(&mut self) -> i32 {
        self.max_user_id += 1;
        self.max_user_id
    }

    // WebSocket API support methods (no permission checks, caller is responsible)

    /// Verify password (without logging in)
    pub fn verify_password(&self, user_id: i32, password: &str) -> bool {
        if let Some(user) = self.users.get(&user_id) {
            return user.get_password_hash() == Self::hash_password(password);
        }
        false
    }

    /// Find user by username
    pub fn find_user_by_username(&self, username: &str) -> Option<&User> {
        self.get_user_by_username(username)
    }

    /// Find user by ID
    pub fn find_user_by_id(&self, user_id: i32) -> Option<&User> {
        self.users.get(&user_id)
    }

    /// Get the next user ID (without allocating)
    pub fn get_next_user_id(&self) -> i32 {
        self.max_user_id + 1
    }

    /// Add a user (no permission check)
    pub fn add_user(&mut self, user: User) -> Result<(), PermissionDeniedException> {
        if self.username_index.contains_key(user.get_username()) {
            return Err(PermissionDeniedException::custom(&format!(
                "Username '{}' already exists.",
                user.get_username()
            )));
        }

        let user_id = user.get_id();
        self.username_index
            .insert(user.get_username().to_string(), user_id);
        if user_id > self.max_user_id {
            self.max_user_id = user_id;
        }
        self.users.insert(user_id, user);
        Ok(())
    }

    /// Remove a user (no permission check)
    pub fn remove_user(&mut self, user_id: i32) -> bool {
        if let Some(user) = self.users.remove(&user_id) {
            self.username_index.remove(user.get_username());
            true
        } else {
            false
        }
    }

    /// Update user permission (no permission check)
    pub fn update_user_permission(
        &mut self,
        user_id: i32,
        perm: Permission,
    ) -> Result<(), PermissionDeniedException> {
        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_permission(perm);
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }

    /// Update user password (no permission check)
    pub fn update_user_password(
        &mut self,
        user_id: i32,
        new_password: &str,
    ) -> Result<(), PermissionDeniedException> {
        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_password_hash(Self::hash_password(new_password));
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }

    /// Update user active status (no permission check)
    pub fn update_user_active(
        &mut self,
        user_id: i32,
        active: bool,
    ) -> Result<(), PermissionDeniedException> {
        if let Some(user) = self.users.get_mut(&user_id) {
            user.set_active(active);
            Ok(())
        } else {
            Err(PermissionDeniedException::custom(&format!(
                "User ID {} not found.",
                user_id
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_create_user_manager() {
        let dir = tempdir().unwrap();
        let manager = UserManager::new(dir.path()).unwrap();

        // Should have default root user
        assert!(manager.has_user_by_username("root"));
    }

    #[test]
    fn test_login_with_default_root() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        assert!(manager.login("root", "root"));
        assert!(manager.is_logged_in());
    }

    #[test]
    fn test_login_wrong_password() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        assert!(!manager.login("root", "wrong"));
        assert!(!manager.is_logged_in());
    }

    #[test]
    fn test_logout() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        manager.login("root", "root");
        assert!(manager.is_logged_in());

        manager.logout();
        assert!(!manager.is_logged_in());
    }

    #[test]
    fn test_root_has_all_permissions() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        manager.login("root", "root");

        assert!(manager.check_permission(Permission::READ));
        assert!(manager.check_permission(Permission::WRITE));
        assert!(manager.check_permission(Permission::DELETE));
        assert!(manager.check_permission(Permission::ROOT));
    }

    #[test]
    fn test_create_user_as_root() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        manager.login("root", "root");

        let user = manager
            .create_user("reader", "pass123", Permission::READ)
            .unwrap();
        assert_eq!(user.get_username(), "reader");
        assert!(user.can_read());
        assert!(!user.can_write());
    }

    #[test]
    fn test_non_root_cannot_create_users() {
        let dir = tempdir().unwrap();
        let mut manager = UserManager::new(dir.path()).unwrap();

        // Create a normal user first
        manager.login("root", "root");
        manager
            .create_user("normaluser", "pass", Permission::READ)
            .unwrap();
        manager.logout();

        // Login as normal user
        manager.login("normaluser", "pass");

        // Should fail to create user
        assert!(manager
            .create_user("hacker", "hack", Permission::ROOT)
            .is_err());
    }

    #[test]
    fn test_persistence() {
        let dir = tempdir().unwrap();
        let path = dir.path().to_path_buf();

        // Create user and save
        {
            let mut manager = UserManager::new(&path).unwrap();
            manager.login("root", "root");
            manager
                .create_user("persistent", "pass123", Permission::READ_WRITE)
                .unwrap();
            manager.commit().unwrap();
        }

        // Reload and verify
        {
            let mut manager = UserManager::new(&path).unwrap();
            assert!(manager.login("persistent", "pass123"));
            assert!(manager.check_permission(Permission::READ));
            assert!(manager.check_permission(Permission::WRITE));
        }
    }
}
