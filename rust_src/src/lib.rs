//! SecScoreDB - A secure score database system
//!
//! This is a Rust rewrite of the original C++23 SecScoreDB project.

pub mod ssdb_type;
pub mod schema;
pub mod permission;
pub mod student;
pub mod group;
pub mod event;
pub mod user;
pub mod file_helper;
pub mod user_manager;
pub mod dynamic_fields;
pub mod secscoredb;

// Re-export main types for convenience
pub use ssdb_type::{t_metadata, EventType, DataBaseFileType};
pub use schema::{FieldType, SchemaDef};
pub use permission::Permission;
pub use student::Student;
pub use group::Group;
pub use event::{Event, INVALID_ID};
pub use user::User;
pub use file_helper::DataBaseFile;
pub use user_manager::{UserManager, PermissionDeniedException};
pub use dynamic_fields::DynamicWrapper;
pub use secscoredb::SecScoreDB;
