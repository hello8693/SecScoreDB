//! Permission system definitions
//!
//! Permissions use bit flags for combination:
//! - NONE   = 0b000 = 0  No permission
//! - READ   = 0b001 = 1  Read-only permission
//! - WRITE  = 0b010 = 2  Write permission (add, modify data)
//! - DELETE = 0b100 = 4  Delete permission (remove records)
//! - ROOT   = 0b111 = 7  All permissions (including user management)

use serde::{Deserialize, Serialize};
use std::ops::{BitAnd, BitOr, Not};

/// Permission flags using bit representation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(transparent)]
pub struct Permission(u8);

impl Permission {
    pub const NONE: Permission = Permission(0);
    pub const READ: Permission = Permission(1 << 0);   // 0b001 = 1
    pub const WRITE: Permission = Permission(1 << 1);  // 0b010 = 2
    pub const DELETE: Permission = Permission(1 << 2); // 0b100 = 4

    // Combined permissions
    pub const READ_WRITE: Permission = Permission(Permission::READ.0 | Permission::WRITE.0);    // 0b011 = 3
    pub const READ_DELETE: Permission = Permission(Permission::READ.0 | Permission::DELETE.0);  // 0b101 = 5
    pub const WRITE_DELETE: Permission = Permission(Permission::WRITE.0 | Permission::DELETE.0); // 0b110 = 6
    pub const ROOT: Permission = Permission(Permission::READ.0 | Permission::WRITE.0 | Permission::DELETE.0); // 0b111 = 7

    /// Create a Permission from a raw u8 value
    pub const fn from_bits(bits: u8) -> Self {
        Permission(bits & 0x07) // Keep only the 3 least significant bits
    }

    /// Get the raw bits
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Check if this permission includes the required permission
    pub const fn has_permission(self, required: Permission) -> bool {
        (self.0 & required.0) == required.0
    }

    /// Add a permission to the current permission set
    pub const fn add_permission(self, to_add: Permission) -> Permission {
        Permission(self.0 | to_add.0)
    }

    /// Remove a permission from the current permission set
    pub const fn remove_permission(self, to_remove: Permission) -> Permission {
        Permission(self.0 & !to_remove.0)
    }

    /// Check if this is the ROOT permission
    pub const fn is_root(self) -> bool {
        self.0 == Self::ROOT.0
    }

    /// Convert to string view (for simple cases)
    pub fn as_str(&self) -> &'static str {
        match self.0 {
            0 => "NONE",
            1 => "READ",
            2 => "WRITE",
            4 => "DELETE",
            3 => "READ_WRITE",
            5 => "READ_DELETE",
            6 => "WRITE_DELETE",
            7 => "ROOT",
            _ => "UNKNOWN",
        }
    }

    /// Convert to detailed string representation
    pub fn to_detailed_string(&self) -> String {
        if *self == Permission::NONE {
            return "NONE".to_string();
        }
        if *self == Permission::ROOT {
            return "ROOT".to_string();
        }

        let mut parts = Vec::new();
        if self.has_permission(Permission::READ) {
            parts.push("READ");
        }
        if self.has_permission(Permission::WRITE) {
            parts.push("WRITE");
        }
        if self.has_permission(Permission::DELETE) {
            parts.push("DELETE");
        }

        if parts.is_empty() {
            "NONE".to_string()
        } else {
            parts.join(" | ")
        }
    }

    /// Parse permission from string
    pub fn from_string(s: &str) -> Permission {
        let s_lower = s.to_lowercase();

        if s_lower == "root" {
            return Permission::ROOT;
        }
        if s_lower == "none" {
            return Permission::NONE;
        }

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
}

impl Default for Permission {
    fn default() -> Self {
        Permission::NONE
    }
}

impl BitOr for Permission {
    type Output = Permission;

    fn bitor(self, rhs: Self) -> Self::Output {
        Permission(self.0 | rhs.0)
    }
}

impl BitAnd for Permission {
    type Output = Permission;

    fn bitand(self, rhs: Self) -> Self::Output {
        Permission(self.0 & rhs.0)
    }
}

impl Not for Permission {
    type Output = Permission;

    fn not(self) -> Self::Output {
        Permission(!self.0 & 0x07) // Keep only 3 bits
    }
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_permission_is_none() {
        let perm = Permission::default();
        assert_eq!(perm.bits(), 0);
    }

    #[test]
    fn test_has_permission_checks_correctly() {
        assert!(Permission::ROOT.has_permission(Permission::READ));
        assert!(Permission::ROOT.has_permission(Permission::WRITE));
        assert!(Permission::ROOT.has_permission(Permission::DELETE));

        assert!(Permission::READ.has_permission(Permission::READ));
        assert!(!Permission::READ.has_permission(Permission::WRITE));
        assert!(!Permission::READ.has_permission(Permission::DELETE));

        assert!(Permission::READ_WRITE.has_permission(Permission::READ));
        assert!(Permission::READ_WRITE.has_permission(Permission::WRITE));
        assert!(!Permission::READ_WRITE.has_permission(Permission::DELETE));
    }

    #[test]
    fn test_add_permission_combines_correctly() {
        let mut perm = Permission::NONE;
        perm = perm.add_permission(Permission::READ);
        assert!(perm.has_permission(Permission::READ));
        assert!(!perm.has_permission(Permission::WRITE));

        perm = perm.add_permission(Permission::WRITE);
        assert!(perm.has_permission(Permission::READ));
        assert!(perm.has_permission(Permission::WRITE));
        assert_eq!(perm, Permission::READ_WRITE);
    }

    #[test]
    fn test_remove_permission_works_correctly() {
        let mut perm = Permission::ROOT;
        perm = perm.remove_permission(Permission::DELETE);
        assert!(perm.has_permission(Permission::READ));
        assert!(perm.has_permission(Permission::WRITE));
        assert!(!perm.has_permission(Permission::DELETE));
        assert_eq!(perm, Permission::READ_WRITE);
    }

    #[test]
    fn test_bitwise_or_operator() {
        let perm = Permission::READ | Permission::WRITE;
        assert_eq!(perm, Permission::READ_WRITE);

        let perm2 = Permission::READ | Permission::DELETE;
        assert_eq!(perm2, Permission::READ_DELETE);
    }

    #[test]
    fn test_bitwise_and_operator() {
        let perm = Permission::ROOT & Permission::READ;
        assert_eq!(perm, Permission::READ);

        let perm2 = Permission::READ_WRITE & Permission::READ;
        assert_eq!(perm2, Permission::READ);
    }

    #[test]
    fn test_bitwise_not_operator() {
        let perm = !Permission::READ;
        assert!(!perm.has_permission(Permission::READ));
        assert!(perm.has_permission(Permission::WRITE));
        assert!(perm.has_permission(Permission::DELETE));
    }

    #[test]
    fn test_permission_to_string_view() {
        assert_eq!(Permission::NONE.as_str(), "NONE");
        assert_eq!(Permission::READ.as_str(), "READ");
        assert_eq!(Permission::WRITE.as_str(), "WRITE");
        assert_eq!(Permission::DELETE.as_str(), "DELETE");
        assert_eq!(Permission::ROOT.as_str(), "ROOT");
    }

    #[test]
    fn test_permission_to_detailed_string() {
        assert_eq!(Permission::NONE.to_detailed_string(), "NONE");
        assert_eq!(Permission::ROOT.to_detailed_string(), "ROOT");
        assert_eq!(Permission::READ_WRITE.to_detailed_string(), "READ | WRITE");
    }

    #[test]
    fn test_parse_permission_from_string() {
        assert_eq!(Permission::from_string("ROOT"), Permission::ROOT);
        assert_eq!(Permission::from_string("root"), Permission::ROOT);
        assert_eq!(Permission::from_string("NONE"), Permission::NONE);
        assert_eq!(Permission::from_string("READ"), Permission::READ);
        assert_eq!(Permission::from_string("READ | WRITE"), Permission::READ_WRITE);
        assert_eq!(Permission::from_string("read write delete"), Permission::ROOT);
    }

    #[test]
    fn test_is_root() {
        assert!(Permission::ROOT.is_root());
        assert!(!Permission::READ.is_root());
        assert!(!Permission::READ_WRITE.is_root());
    }
}
