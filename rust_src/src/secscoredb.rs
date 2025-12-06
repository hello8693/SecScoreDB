//! SecScoreDB - Main database class

use crate::dynamic_fields::DynamicWrapper;
use crate::event::{Event, INVALID_ID};
use crate::file_helper::DataBaseFile;
use crate::group::Group;
use crate::permission::Permission;
use crate::schema::SchemaDef;
use crate::student::Student;
use crate::user_manager::{PermissionDeniedException, UserManager};
use std::collections::HashMap;
use std::path::Path;

/// Error type for SecScoreDB operations
#[derive(Debug)]
pub enum SecScoreDBError {
    Io(std::io::Error),
    NotFound(String),
    AlreadyExists(String),
    SchemaNotInitialized(String),
    Permission(PermissionDeniedException),
}

impl std::fmt::Display for SecScoreDBError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecScoreDBError::Io(e) => write!(f, "IO error: {}", e),
            SecScoreDBError::NotFound(msg) => write!(f, "{}", msg),
            SecScoreDBError::AlreadyExists(msg) => write!(f, "{}", msg),
            SecScoreDBError::SchemaNotInitialized(msg) => write!(f, "{}", msg),
            SecScoreDBError::Permission(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for SecScoreDBError {}

impl From<std::io::Error> for SecScoreDBError {
    fn from(e: std::io::Error) -> Self {
        SecScoreDBError::Io(e)
    }
}

impl From<PermissionDeniedException> for SecScoreDBError {
    fn from(e: PermissionDeniedException) -> Self {
        SecScoreDBError::Permission(e)
    }
}

/// The main SecScoreDB database class
pub struct SecScoreDB {
    stu_db: DataBaseFile,
    grp_db: DataBaseFile,
    evt_db: DataBaseFile,
    stu: HashMap<i32, Student>,
    evt: HashMap<i32, Event>,
    grp: HashMap<i32, Group>,

    // User manager
    user_manager: UserManager,

    // Schema
    stu_schema: SchemaDef,
    grp_schema: SchemaDef,

    // ID counters
    max_event_id: i32,
    max_student_id: i32,
    max_group_id: i32,
}

impl SecScoreDB {
    /// Create a new SecScoreDB with the specified path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, SecScoreDBError> {
        let path = path.as_ref();

        let stu_db = DataBaseFile::new(path.join("students.bin"))?;
        let grp_db = DataBaseFile::new(path.join("groups.bin"))?;
        let evt_db = DataBaseFile::new(path.join("events.bin"))?;

        let stu = stu_db.load_all::<Student>()?;
        let grp = grp_db.load_all::<Group>()?;
        let evt = evt_db.load_all::<Event>()?;

        let user_manager = UserManager::new(path)?;

        // Calculate max IDs
        let max_event_id = evt.keys().copied().max().unwrap_or(0);
        let max_student_id = stu.keys().copied().max().unwrap_or(0);
        let max_group_id = grp.keys().copied().max().unwrap_or(0);

        Ok(Self {
            stu_db,
            grp_db,
            evt_db,
            stu,
            evt,
            grp,
            user_manager,
            stu_schema: SchemaDef::new(),
            grp_schema: SchemaDef::new(),
            max_event_id,
            max_student_id,
            max_group_id,
        })
    }

    // ============================================================
    // User Management & Permissions
    // ============================================================

    /// Get the user manager
    pub fn user_manager(&self) -> &UserManager {
        &self.user_manager
    }

    /// Get the user manager mutably
    pub fn user_manager_mut(&mut self) -> &mut UserManager {
        &mut self.user_manager
    }

    /// User login
    pub fn login(&mut self, username: &str, password: &str) -> bool {
        self.user_manager.login(username, password)
    }

    /// User logout
    pub fn logout(&mut self) {
        self.user_manager.logout();
    }

    /// Check if a user is logged in
    pub fn is_logged_in(&self) -> bool {
        self.user_manager.is_logged_in()
    }

    /// Check if the current user has the specified permission
    pub fn check_permission(&self, perm: Permission) -> bool {
        self.user_manager.check_permission(perm)
    }

    /// Require a permission, throw an error if not met
    pub fn require_permission(
        &self,
        perm: Permission,
        operation: &str,
    ) -> Result<(), PermissionDeniedException> {
        self.user_manager.require_permission(perm, operation)
    }

    // ============================================================
    // Schema Initialization
    // ============================================================

    /// Initialize the student schema
    pub fn init_student_schema(&mut self, schema: SchemaDef) {
        self.stu_schema = schema;
    }

    /// Initialize the group schema
    pub fn init_group_schema(&mut self, schema: SchemaDef) {
        self.grp_schema = schema;
    }

    /// Get the student schema
    pub fn student_schema(&self) -> &SchemaDef {
        &self.stu_schema
    }

    /// Get the group schema
    pub fn group_schema(&self) -> &SchemaDef {
        &self.grp_schema
    }

    fn assert_student_schema(&self) -> Result<(), SecScoreDBError> {
        if self.stu_schema.is_empty() {
            return Err(SecScoreDBError::SchemaNotInitialized(
                "Operation failed: Student Schema is not initialized.".to_string(),
            ));
        }
        Ok(())
    }

    fn assert_group_schema(&self) -> Result<(), SecScoreDBError> {
        if self.grp_schema.is_empty() {
            return Err(SecScoreDBError::SchemaNotInitialized(
                "Operation failed: Group Schema is not initialized.".to_string(),
            ));
        }
        Ok(())
    }

    // ============================================================
    // ID Allocation
    // ============================================================

    /// Allocate a new student ID
    pub fn allocate_student_id(&mut self) -> i32 {
        self.max_student_id += 1;
        self.max_student_id
    }

    /// Allocate a new group ID
    pub fn allocate_group_id(&mut self) -> i32 {
        self.max_group_id += 1;
        self.max_group_id
    }

    // ============================================================
    // Queries
    // ============================================================

    /// Check if a student exists
    pub fn has_student(&self, id: i32) -> bool {
        self.stu.contains_key(&id)
    }

    /// Check if a group exists
    pub fn has_group(&self, id: i32) -> bool {
        self.grp.contains_key(&id)
    }

    /// Get all students
    pub fn students(&self) -> &HashMap<i32, Student> {
        &self.stu
    }

    /// Get all groups
    pub fn groups(&self) -> &HashMap<i32, Group> {
        &self.grp
    }

    // ============================================================
    // Create Operations
    // ============================================================

    /// Create a new student with the specified ID
    pub fn create_student(&mut self, id: i32) -> Result<DynamicWrapper<Student>, SecScoreDBError> {
        if self.stu.contains_key(&id) {
            return Err(SecScoreDBError::AlreadyExists(format!(
                "Create failed: Student ID {} already exists.",
                id
            )));
        }

        let mut s = Student::new();
        s.set_id(id);

        self.max_student_id = self.max_student_id.max(id);
        self.stu.insert(id, s);

        Ok(DynamicWrapper::new(
            self.stu.get_mut(&id).unwrap(),
            &self.stu_schema,
        ))
    }

    /// Add an existing student
    pub fn add_student(&mut self, s: Student) -> Result<DynamicWrapper<Student>, SecScoreDBError> {
        let id = s.get_id();
        if self.stu.contains_key(&id) {
            return Err(SecScoreDBError::AlreadyExists(format!(
                "Add failed: Student ID {} already exists.",
                id
            )));
        }

        self.max_student_id = self.max_student_id.max(id);
        self.stu.insert(id, s);

        Ok(DynamicWrapper::new(
            self.stu.get_mut(&id).unwrap(),
            &self.stu_schema,
        ))
    }

    /// Create a new group with the specified ID
    pub fn create_group(&mut self, id: i32) -> Result<DynamicWrapper<Group>, SecScoreDBError> {
        if self.grp.contains_key(&id) {
            return Err(SecScoreDBError::AlreadyExists(format!(
                "Create failed: Group ID {} already exists.",
                id
            )));
        }

        let mut g = Group::new();
        g.set_id(id);

        self.max_group_id = self.max_group_id.max(id);
        self.grp.insert(id, g);

        Ok(DynamicWrapper::new(
            self.grp.get_mut(&id).unwrap(),
            &self.grp_schema,
        ))
    }

    /// Add an existing group
    pub fn add_group(&mut self, g: Group) -> Result<DynamicWrapper<Group>, SecScoreDBError> {
        let id = g.get_id();
        if self.grp.contains_key(&id) {
            return Err(SecScoreDBError::AlreadyExists(format!(
                "Add failed: Group ID {} already exists.",
                id
            )));
        }

        self.max_group_id = self.max_group_id.max(id);
        self.grp.insert(id, g);

        Ok(DynamicWrapper::new(
            self.grp.get_mut(&id).unwrap(),
            &self.grp_schema,
        ))
    }

    // ============================================================
    // Get Operations
    // ============================================================

    /// Get a student by ID
    pub fn get_student(&mut self, id: i32) -> Result<DynamicWrapper<Student>, SecScoreDBError> {
        if !self.stu.contains_key(&id) {
            return Err(SecScoreDBError::NotFound(format!(
                "Student ID {} not found.",
                id
            )));
        }

        Ok(DynamicWrapper::new(
            self.stu.get_mut(&id).unwrap(),
            &self.stu_schema,
        ))
    }

    /// Get a student reference by ID (immutable)
    pub fn get_student_ref(&self, id: i32) -> Option<&Student> {
        self.stu.get(&id)
    }

    /// Get a group by ID
    pub fn get_group(&mut self, id: i32) -> Result<DynamicWrapper<Group>, SecScoreDBError> {
        if !self.grp.contains_key(&id) {
            return Err(SecScoreDBError::NotFound(format!(
                "Group ID {} not found.",
                id
            )));
        }

        Ok(DynamicWrapper::new(
            self.grp.get_mut(&id).unwrap(),
            &self.grp_schema,
        ))
    }

    /// Get a group reference by ID (immutable)
    pub fn get_group_ref(&self, id: i32) -> Option<&Group> {
        self.grp.get(&id)
    }

    // ============================================================
    // Delete Operations
    // ============================================================

    /// Delete a student by ID
    pub fn delete_student(&mut self, id: i32) -> bool {
        self.stu.remove(&id).is_some()
    }

    /// Delete a group by ID
    pub fn delete_group(&mut self, id: i32) -> bool {
        self.grp.remove(&id).is_some()
    }

    /// Delete students matching a predicate
    pub fn delete_students_by<F>(&mut self, pred: F) -> usize
    where
        F: Fn(&Student, &SchemaDef) -> bool,
    {
        let to_delete: Vec<i32> = self
            .stu
            .iter()
            .filter_map(|(&id, student)| {
                if pred(student, &self.stu_schema) {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();

        let count = to_delete.len();
        for id in to_delete {
            self.stu.remove(&id);
        }
        count
    }

    /// Delete groups matching a predicate
    pub fn delete_groups_by<F>(&mut self, pred: F) -> usize
    where
        F: Fn(&Group, &SchemaDef) -> bool,
    {
        let to_delete: Vec<i32> = self
            .grp
            .iter()
            .filter_map(|(&id, group)| {
                if pred(group, &self.grp_schema) {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();

        let count = to_delete.len();
        for id in to_delete {
            self.grp.remove(&id);
        }
        count
    }

    // ============================================================
    // Event Operations
    // ============================================================

    /// Add an event
    pub fn add_event(&mut self, mut e: Event) -> i32 {
        let input_id = e.get_id();
        if input_id == INVALID_ID {
            // Allocate new ID
            self.max_event_id += 1;
            e.set_id(self.max_event_id);
        } else {
            if self.evt.contains_key(&input_id) {
                panic!(
                    "Add Event using ID {} failed: ID already exists.",
                    input_id
                );
            }
            self.max_event_id = self.max_event_id.max(input_id);
        }

        let event_id = e.get_id();
        self.evt.insert(event_id, e);
        event_id
    }

    /// Set an event's erased flag
    pub fn set_event_erased(&mut self, id: i32, erased: bool) -> Result<(), SecScoreDBError> {
        if let Some(event) = self.evt.get_mut(&id) {
            event.set_erased(erased);
            Ok(())
        } else {
            Err(SecScoreDBError::NotFound(format!(
                "Event ID {} not found.",
                id
            )))
        }
    }

    /// Get events matching a predicate
    pub fn get_events<F>(&self, pred: F) -> Vec<&Event>
    where
        F: Fn(&Event) -> bool,
    {
        self.evt.values().filter(|e| pred(e)).collect()
    }

    // ============================================================
    // Persistence
    // ============================================================

    /// Commit all changes to disk
    pub fn commit(&self) -> Result<(), SecScoreDBError> {
        self.stu_db.save_all(&self.stu)?;
        self.grp_db.save_all(&self.grp)?;
        self.evt_db.save_all(&self.evt)?;
        self.user_manager.commit()?;
        Ok(())
    }
}

impl Drop for SecScoreDB {
    fn drop(&mut self) {
        if let Err(e) = self.commit() {
            eprintln!("[SSDB Error] Failed to save DB on exit: {}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::FieldType;
    use crate::ssdb_type::EventType;
    use tempfile::tempdir;

    fn create_test_schemas() -> (SchemaDef, SchemaDef) {
        let mut student_schema = SchemaDef::new();
        student_schema.insert("name".to_string(), FieldType::String);
        student_schema.insert("age".to_string(), FieldType::Int);
        student_schema.insert("score".to_string(), FieldType::Double);

        let mut group_schema = SchemaDef::new();
        group_schema.insert("title".to_string(), FieldType::String);
        group_schema.insert("level".to_string(), FieldType::Int);

        (student_schema, group_schema)
    }

    #[test]
    fn test_create_database_directory() {
        let dir = tempdir().unwrap();
        let db = SecScoreDB::new(dir.path()).unwrap();
        assert!(dir.path().exists());
        drop(db);
    }

    #[test]
    fn test_initialize_schemas() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, group_schema) = create_test_schemas();

        db.init_student_schema(student_schema);
        db.init_group_schema(group_schema);

        assert_eq!(db.student_schema().len(), 3);
        assert_eq!(db.group_schema().len(), 2);
    }

    #[test]
    fn test_create_student() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        {
            let mut student = db.create_student(1001).unwrap();
            student.set_string("name", "Alice").unwrap();
            student.set_int("age", 20).unwrap();
            student.set_double("score", 95.5).unwrap();
        }

        assert!(db.has_student(1001));
        assert_eq!(db.students().len(), 1);
    }

    #[test]
    fn test_get_student() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        {
            let mut created = db.create_student(1001).unwrap();
            created.set_string("name", "Bob").unwrap();
            created.set_int("age", 21).unwrap();
            created.set_double("score", 88.0).unwrap();
        }

        {
            let retrieved = db.get_student(1001).unwrap();
            assert_eq!(retrieved.get_string("name").unwrap(), "Bob");
            assert_eq!(retrieved.get_int("age").unwrap(), 21);
            assert!((retrieved.get_double("score").unwrap() - 88.0).abs() < f64::EPSILON);
        }
    }

    #[test]
    fn test_create_student_duplicate_id() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        db.create_student(1001).unwrap();
        assert!(db.create_student(1001).is_err());
    }

    #[test]
    fn test_get_nonexistent_student() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        assert!(db.get_student(9999).is_err());
    }

    #[test]
    fn test_delete_student() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        db.create_student(1001).unwrap();
        assert!(db.has_student(1001));

        let deleted = db.delete_student(1001);
        assert!(deleted);
        assert!(!db.has_student(1001));
    }

    #[test]
    fn test_delete_nonexistent_student() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (student_schema, _) = create_test_schemas();
        db.init_student_schema(student_schema);

        let deleted = db.delete_student(9999);
        assert!(!deleted);
    }

    #[test]
    fn test_create_group() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();
        let (_, group_schema) = create_test_schemas();
        db.init_group_schema(group_schema);

        {
            let mut group = db.create_group(2001).unwrap();
            group.set_string("title", "Class A").unwrap();
            group.set_int("level", 3).unwrap();
        }

        assert!(db.has_group(2001));
        assert_eq!(db.groups().len(), 1);
    }

    #[test]
    fn test_add_event() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();

        let e = Event::with_params(INVALID_ID, EventType::Student, 1001, "Test event".to_string(), 1, 10);
        let event_id = db.add_event(e);

        assert!(event_id > 0);
    }

    #[test]
    fn test_get_events() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();

        db.add_event(Event::with_params(INVALID_ID, EventType::Student, 1001, "Event 1".to_string(), 1, 10));
        db.add_event(Event::with_params(INVALID_ID, EventType::Student, 1002, "Event 2".to_string(), 1, -5));
        db.add_event(Event::with_params(INVALID_ID, EventType::Group, 2001, "Event 3".to_string(), 1, 20));

        let all_events = db.get_events(|_| true);
        assert_eq!(all_events.len(), 3);

        let student_events = db.get_events(|e| e.get_event_type() == EventType::Student);
        assert_eq!(student_events.len(), 2);
    }

    #[test]
    fn test_set_event_erased() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();

        let event_id = db.add_event(Event::with_params(INVALID_ID, EventType::Student, 1001, "Test".to_string(), 1, 10));

        db.set_event_erased(event_id, true).unwrap();

        let erased_events = db.get_events(|e| e.is_erased());
        assert_eq!(erased_events.len(), 1);
    }

    #[test]
    fn test_allocate_ids() {
        let dir = tempdir().unwrap();
        let mut db = SecScoreDB::new(dir.path()).unwrap();

        let id1 = db.allocate_student_id();
        let id2 = db.allocate_student_id();
        let id3 = db.allocate_student_id();

        assert_eq!(id2, id1 + 1);
        assert_eq!(id3, id2 + 1);

        let gid1 = db.allocate_group_id();
        let gid2 = db.allocate_group_id();

        assert_eq!(gid2, gid1 + 1);
    }

    #[test]
    fn test_persistence_commit_and_reload() {
        let dir = tempdir().unwrap();
        let path = dir.path().to_path_buf();
        let (student_schema, _) = create_test_schemas();

        // Create data and commit
        {
            let mut db = SecScoreDB::new(&path).unwrap();
            db.init_student_schema(student_schema.clone());

            {
                let mut student = db.create_student(1001).unwrap();
                student.set_string("name", "Persistent").unwrap();
                student.set_int("age", 25).unwrap();
                student.set_double("score", 100.0).unwrap();
            }

            db.commit().unwrap();
        }

        // Reload and verify
        {
            let mut db = SecScoreDB::new(&path).unwrap();
            db.init_student_schema(student_schema);

            assert!(db.has_student(1001));

            let student = db.get_student(1001).unwrap();
            assert_eq!(student.get_string("name").unwrap(), "Persistent");
            assert_eq!(student.get_int("age").unwrap(), 25);
            assert!((student.get_double("score").unwrap() - 100.0).abs() < f64::EPSILON);
        }
    }
}
