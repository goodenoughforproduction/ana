use uuid;

#[derive(Debug, Clone)]
pub struct UserID {
    pub value: uuid::Uuid,
}

impl Default for UserID {
    fn default() -> Self {
        Self {
            value: uuid::Uuid::now_v7(),
        }
    }
}

impl UserID {
    pub fn new(&self, value: uuid::Uuid) -> Self {
        Self { value }
    }
}
