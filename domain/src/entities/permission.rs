#[derive(Debug, Clone)]
pub struct PermissionEntity {
    pub name: String,
}

impl PermissionEntity {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
