use crate::entities::permission::PermissionEntity;
use crate::value_objects::*;

#[derive(Debug, Clone)]
pub struct GroupEntity {
    pub id: GroupID,
    pub name: String,
    pub permissions: Vec<PermissionEntity>,
}

impl GroupEntity {
    pub fn new(name: String) -> Self {
        Self {
            id: GroupID::default(),
            name,
            permissions: vec![],
        }
    }
    pub fn add_permission(&mut self, permission: PermissionEntity) {
        self.permissions.push(permission);
    }
}
